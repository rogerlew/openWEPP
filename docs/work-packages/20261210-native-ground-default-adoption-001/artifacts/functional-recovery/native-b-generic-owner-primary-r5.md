# Generic cold owner — primary seal and lineage verification R5

Static plus supplied execution evidence: same-review verification of the frozen
run-seal and daily auxiliary-lineage corrections only. I inspected the exact
source and retained logs. I did not run Cargo, a cold trajectory, or the full
regression.

Reviewed source SHA-256 identities:

- `direct_runtime/00_core_frames.rs` — `3c8340b1b285bf7e5590b4d4cffd81009c987d7a0c19be43dc6cead971f9095f`
- `direct_runtime/03_executor.rs` — `c7ab21c0e26eb2d515b1a316908b7d678e6e891bea5f47ff64a05172b690ccd6`
- `native_ground.rs` — `e9f6a9d8eef5d421f7c5c9eb5687b0365a8c15052496ba8ae9f7e8162f871493`
- runner `hillslope/supplied_native.rs` — `defb5595eb2f38c85c5ae35272094c47e90e7a018cf56bad092ccf5f3d718539`

Retained evidence inspected:

- `native-b-run-seal-r7.log` — SHA-256 `fbad294bcfdd4d4dc87352e969ac42b2851c84bc4c34d579702e260f78e4347e`, reports two tests PASS.
- `native-b-lineage-seal-r9.log` — SHA-256 `0aa07babea5e6dbd6002d72a9603293991a710be2e9bc0d2ec65ceb5f07f143e`, reports two tests PASS and package checks PASS.
- `native-b-lineage-seal-preservation-r8.log` — SHA-256 `a0055de9a65bb1ceb4a858eaa92b253535338643febe243addbb4d459ecd2916`, reports 13 focused tests PASS and package checks; its subsequent strict Clippy invocation fails and is not lint acceptance.

## Findings

### MEDIUM — first-install failure rollback and retry are correct by inspection but not directly exercised

The seal is installed only on the cloned candidate/day frame. The outer daily
transaction retains the pre-call frame and restores it on every error, so a
failure after provisional seal installation cannot commit the seal to the live
frame. This is a sound transaction design, and the nearby rollback tests support
the general candidate-commit mechanism.

The retained evidence does not directly exercise the important first-day case:
a completely valid run/day admission installs the seal on the candidate, physical
execution then fails, the live frame remains unsealed and otherwise byte-for-byte
unchanged, and a valid retry succeeds and equals an uninterrupted control. This
is evidence debt rather than a source correctness defect, but it remains material
at this new public custody seam.

The smallest supported regression is a PC5-valid positive first endpoint whose
mass makes the resulting occupied snow inventory exceed the already-authorized
generic-cold support interval `[4, 11] kg m^-2`. Qualification and the initial
bare-clock endpoint acceptance should succeed on the candidate; the following
occupied clock should return the existing typed `generic cold support` error.
Assert the live frame is unchanged and retains no run seal, then execute the
existing valid warm/null qualified batch on that same frame and compare it with
an uninterrupted control. Label this as an unsupported-candidate-state negative,
not as new physical support. A corruption that rejects before owner execution is
weaker because it does not prove rollback after provisional seal installation.

## Same-review dispositions closed

- **Cross-batch substitution HIGH: closed.** One opaque `Arc`-identity seal is
  minted by complete-run qualification, cloned into every private day, persisted
  in the owner/frame, and compared before inner execution. The retained test uses
  two independently qualified, otherwise compatible runs with different support/
  site and disjoint auxiliary IDs: A day 0 succeeds, B day 1 rejects with exact
  `supplied_native_v2.run_seal` taxonomy and an unchanged frame, and A day 1 then
  succeeds. This is the required real V2 success/rejection path, not a helper-only
  assertion.
- **Auxiliary-lineage negative/V1 evidence: closed.** The production inventory
  derives exactly 96 auxiliary thermal/cover IDs from the 48 accepted immutable
  clock records. The exact successor proof requires the prior set, 24 requests,
  and all derived auxiliaries with no aliases or extras. A real warm V2 path proves
  the positive 24+96 case. The mutation matrix covers missing, replaced/foreign,
  duplicate, request-aliasing, and owner-only-extra auxiliary identities and
  proves typed rejection with unchanged frame. Although the mutation carrier is
  the existing V1 commit fixture, the predicate and inventory are shared and the
  real V2 success exercises the V2 derivation; together these are adequate without
  adding a production mutation surface. V1's empty auxiliary vector is asserted.
- **No science widening:** these changes add custody identity and exact lineage
  checks only. They do not alter solver arithmetic, forcing, thresholds, endpoint
  physics, or publication schema.

## Residual risk and missing tests

- The first-install post-seal failure/rollback/retry regression above remains open.
- Owner R3's nonzero phase/hydraulic bridge evidence and Null-versus-Zero physical/
  custody comparisons remain separate open evidence items; this review does not
  waive them.
- Strict Clippy is not passed by the cited r8 log. Sink/output acceptance, actual
  cold execution, full regression, performance, full B, and default adoption are
  outside this bounded verdict.

## Verdict

**PASS for the frozen cross-batch run-seal and auxiliary-lineage source changes
and their focused evidence. HOLD on the one MEDIUM first-install rollback/retry
evidence item.** No production blocker remains in this bounded seal/lineage scope;
this is not an owner-wide, trajectory, full-B, or default-adoption approval.
