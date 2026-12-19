# Correctness / science-authority review

Reviewer: `/root/correctness` (independent Rust correctness reviewer).  Scope:
prospective SC-NATIVEGROUND-001 revision 45, its expected-red test, and the
unresolved-common-node protocol/capture artifacts at base
`510eb850d44e3694bed57118e6d108fea2239f74` plus the reviewed working diff.

**Static:** inspected the governing work-package/review/science-contract
instructions, package acceptance and principal continuation decision,
SC-NATIVEGROUND revisions 19 and 36--45, SC-SNOWENERGY
`INV-SNOWENERGY-026`, the changed expected-red test, the frozen independent
event-localization protocol, the unresolved response protocol, and its capture
script.  **Ran:** read-only source/diff searches only.  I did not run a Rust
test, comparator, capture, or workflow; the parent-owned order-16 capture was
still running and is supplied evidence, not reviewer-executed evidence.

## Findings

1. **High — the prescribed RK4 suspension localizer has no admissible endpoint
   derivative and therefore is not an executable numerical algorithm.**
   `docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:2480`
   requires classical RK4 coarse/full and two-half proposals through `x=1`, but
   `:2492` says the exact endpoint has no resolved-exchange derivative and
   `:2500` prohibits the optical/radiative/vapor/contact RHS at or below that
   endpoint.  The existing classical RK4 implementation evaluates `k4` at
   `x+dx` (`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:1011`),
   so the authority simultaneously requires and forbids the final stage.  An
   epsilon evaluation is correctly prohibited, but no one-sided-limit stage,
   endpoint-safe tableau, or other canonical construction replaces it.  The
   same section says `Hs=0` or `S=f` is selected first without specifying a
   deterministic competing-root bracket/order; the simultaneous case is only
   declared ambiguous.  Before localizer implementation, amend the authority
   with one complete endpoint derivative construction and an accepted-prefix
   algorithm that selects/localizes the earliest clock, phase, or suspension
   boundary without evaluating outside either regime.  Retaining the current
   typed unsupported boundary is safe.

2. **High — the unresolved common-node continuation remains descriptive, not
   production physics authority.**  SC-NATIVEGROUND-001 `:2503-2537` and
   `artifacts/unresolved-common-node-response-protocol.md:26-33` name state and
   qualitative ordering, but do not define the complete state equations and
   domains needed to advance it: the piecewise `H,S,B,W,I,T` inversion and
   derivatives; signed vapor mass and donor enthalpy; radiation receiver
   equations; contact and soil-face pairs; melt/refreeze/drain chronology;
   event competition; controller/error state; and ownerwise receipt/closure
   equations.  `Lf*(S+B)` is also called a “capacity” at
   SC-NATIVEGROUND-001 `:2506-2507` although it is a latent-energy threshold,
   while the protocol does not preserve the explicit phase-dependent
   `2106*I + 4218*W` capacity needed before projection.  Finally, positive-time
   response at `m<=1` must explicitly establish new native-ground ownership and
   mutual exclusion/supersession relative to
   `SC-SNOWENERGY-001#INV-SNOWENERGY-026`, which currently suspends all thermal,
   radiation, conduction, vapor, sublimation, and melt exchange there.  Supply
   those equations, units, guards, and exact regime-owner cutover in canonical
   authority before replacing `Unsupported("ordinary unresolved common-node response")`.

3. **High — the running capture cannot satisfy its frozen qualification
   protocol or inherited numerical-accuracy obligations.**
   `artifacts/unresolved-common-node-response-protocol.md:14-24` requires
   retained primitive `R/T`, independent capture-versus-preparation
   reconstruction, dense checks, and inherited refinement/omission evidence.
   `artifacts/capture_unresolved_common_node_support.py:25-43` runs only
   spectral `rule(16)`, discards `R_face/T_face` after deriving four factors,
   stores only `mass/result/nodes`, and performs only finite/error-field and
   derived-range checks.  It therefore cannot independently reconstruct its
   derived factors or passivity, compare order 16 with the inherited order-32
   accuracy reference, exercise the promised sampled/dense points, or bind an
   independently authenticated primitive asset.  Self-consistency of the same
   derived array is not independent qualification.  Preserve the current run
   as diagnostic/order-16 evidence; do not edit its frozen source in flight.
   A separately identified corrected primitive-retaining capture and order-32
   comparison is required, with the need for the additional capture recorded
   as this review defect.

4. **High — publication and restart custody for the new regime are not
   specified.**  SC-NATIVEGROUND-001 `:2529-2537` only says that basis identity
   is restart custody and that an event representation is versioned.  It does
   not define a closed V4 sink/event grammar, exact basis ID/digest fields,
   common-node pre/event/post states and gross integrals, or revision-44
   checkpoint/restore validation.  Existing V3 is phase-continuation-specific
   and cannot truthfully encode a surviving common-node ice interval or the new
   basis.  Define V4 plus exact checkpoint custody, reconstruction scales,
   header-first dispatch, V1/V2/V3 byte preservation, rollback, and
   uninterrupted/resumed equality before any new regime is published or
   restart-qualified.

5. **Medium — the sole expected-red test is an error-label target, not
   localizer evidence.**
   `crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs:3684`
   asks one trajectory to return the future unsupported string, but does not
   observe the accepted event time/state, prove no RHS call at/below support,
   distinguish an interior event from a rejected trial, or cover no-crossing,
   exact-end, phase competition, and rollback.  It is acceptable as one
   red-before-production guard, but it cannot be cited as numerical or
   authority qualification.  Add the revision-45 vector set after the endpoint
   and competing-boundary algorithm is corrected.

## Residual risk and missing tests

No executed evidence yet qualifies event time, one-sided state, the 0--1
response, common-node conservation, closure scales, publication, or restart.
The continuation protocol's blanket absolute `1e-9 kg m^-2` / `1e-6 J m^-2`
statement also needs to preserve the inherited support-specific scales: V2
per-clock/prefix absolute checks, daily relative checks and uncancelled operand
scales, distinct represented-layer lifecycle tolerances, and both sides of
internal contact.  Required correction evidence includes endpoint-safe
coarse/two-half refinement, competing-boundary poison vectors, primitive
order-16/order-32 and dense preparation reconstruction, phase/vapor/receiver
closure from independent operands, V4 schema poison/byte tests, and fresh-process
checkpoint/retry/late-rollback tests.

## Verdict

**BLOCKED before production implementation or qualification.**  The bounded
regime designation, conservation-preserving revision-19 instantaneous
projection, atomic unsupported outcome, prohibition on V1/V2 extension/bare
substitution, historical baseline retention, and expected-red intent are
acceptable to retain.  They do not yet authorize the localizer, positive-time
unresolved continuation, publication, or restart.  Re-review the corrected
authority/protocol with this same reviewer before production use.
