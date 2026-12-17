# Native B V2 custody-authority primary review r1

Reviewer: `native_recovery_correctness`

Evidence class: **Static**. This review covers only the prospective
SC-NATIVEPARAM revision 17 / SC-NATIVEGROUND revision 37 identity, cover input,
chronology, daily-scale clarification, and associated impact-map additions. It
does not review or accept an implementation or trajectory.

## Initial verdict

**HOLD before authority adoption.** The core identity design is compatible and
closes the discovered wire gaps, but two wording/metadata defects and one
qualification-scope ambiguity require correction.

## Findings

1. **HIGH — combined contact-scale wording is ambiguous and can authorize an
   under-scaled combined fold.** NG37 says ground already contains the actual
   signed contact and both detailed absolute contacts, so combined folds do not
   add an extra contact operand or scale. Read literally, this can omit the
   snow-side contact scale when ground and snow are combined. Revision 36
   requires the combined residual and scale to be the ground receiver fold plus
   the snow receiver fold: signed contact appears with opposite signs and
   cancels in the combined residual, while each receiver's absolute contact
   operand remains in its own scale. Only a third synthetic contact term is
   prohibited. State that arithmetic explicitly.

2. **MEDIUM — canonical metadata remains stale.** The contract index still
   reports NativeGround v36 and NativeParam v16 with the 2026-12-16 notes. Their
   Binding Exposure Index rows likewise cite Revision 36/16 and do not identify
   the new revision-37 custody completion. Update the index and BEI sources/
   notes for revisions 37/17 while preserving `unpromoted-binding`, the existing
   dual-review disposition only after both reviews complete, and every
   numerical/implementation/full-B/default HOLD.

3. **MEDIUM — arbitrary sigma schema authority is not clearly separated from
   the sole bounded numerical control.** NP17 correctly fixes the first control
   at the inherited `sigma_topo_m=25 m`, but immediately says every supplied
   nonnegative finite sigma uses the unchanged cover law. That is sound static
   schema/law authority, yet can be read as numerical qualification for arbitrary
   cover histories. Clarify that other finite sigma values are admitted by the
   closed schema and existing SC-SNOWCOVER law only; their coupled cold
   trajectories remain numerical/implementation qualification HOLD. The first
   prescribed control remains exactly 25 m.

## Verified design

- Required finite sigma and closed provenance remove the implicit/default cover
  parameter and retain the existing 25 m assumed-control value without claiming
  observation or calibration.
- Numeric SnowCover slots `tile=0,provider=0` are explicitly run-local and bound
  to the entire immutable external binding. Nonnumeric external IDs are neither
  parsed nor hashed, and equal numeric slots from a foreign binding reject.
- `clock_ordinal=48*d+k`, checked relative support from the declared UTC epoch,
  UTC-date agreement, and shared input/receipt/output/cursor identity close the
  former local-ordinal and Unix/relative-time ambiguity.
- Thermal and cover proposal IDs are positive, globally unique across their
  combined namespace, and disjoint from hourly request interval IDs. Day IDs
  retain their separate established namespace.
- Bare initialization occurs once; later days carry the committed material,
  cover/history, and cursor. Cross-run/restart and second-day controls are named.
- The daily snow endpoint clarification correctly selects day-global endpoints
  once and all 48 clocks' uncancelled operands, rather than summing intermediate
  clock endpoints. Per-clock and prefix endpoints remain separate.
- The three exact-path impact-map additions conservatively bind the raw asset to
  SC-NATIVEPARAM and the module/test to SC-NATIVEGROUND at CRITICAL risk with
  the existing owning-crate hard-invariant gate. The retained original A0
  failure and corrected A0 PASS demonstrate the mapping without weakening a
  suite or guard.

## Evidence limits

No V2 parser, owner installation, restart, publisher, oracle trajectory, or
default path is accepted by this authority review. Contract-derived tests and
all ordinary numerical/implementation qualifications remain mandatory.

## Reviewed hashes

- `SC-NATIVEPARAM-001.md`: `fa28e72e99e0fdc7e1c7466b093bd279b56c3f50413d61e53e7fdccea5426626`
- `SC-NATIVEGROUND-001.md`: `359c94baa076b0a4de4c282e5a5baa441b0579c7aa88292959cedd1adfeff601`
- science-contract index: `78417fcef294de8c305a61faff1db60cd777e7ba145310268ca455e13d6a9bcf`
- authority impact map: `86079397e7eb398efc4abd1a9e5f683af1d1495e071c8689f241d63700d0a72b`
- retained corrected A0 log: `native-b-custody-a0-r2.log`, admitted 48 contracts and 9 science surfaces against base `d24b259438427775e218f3e83b6b62ccd455dbe2`.

## Same-review correction verification

**PASS for the bounded custody authority after correction.** The original HOLD
above is preserved as the reviewer-owned finding record; all three findings are
closed in the corrected source:

- NG37 now states that combined residuals/scales equal the independently
  reconstructed ground plus snow receiver folds. Signed contact cancels between
  the receiver residuals, both receiver-side absolute contact operands remain in
  the summed scale, and only a third synthetic term is prohibited.
- NP17 now limits non-25 m sigma values to schema/static-law authority and
  explicitly retains numerical/trajectory HOLD; the frozen first control
  remains exactly 25 m.
- Both contract headers, the science-contract index, and the two existing BEI
  rows now cite revisions 37/17 and 2026-12-17 while retaining
  `unpromoted-binding` and all implementation/full-B/default HOLD language.

The impact-map additions remain unchanged and conservative. Static formatting
and source anti-evasion were reported PASS by root. Complementary QA remains an
independent adoption requirement; this primary verdict alone is not a dual-
review, implementation, trajectory, or default qualification claim.

Corrected reviewed hashes:

- `SC-NATIVEPARAM-001.md`: `ebf788d05dd3102f641ecd123ddd24c1d1788e93a7d5ac19a2d58ed75e43a4f4`
- `SC-NATIVEGROUND-001.md`: `8b983829974c17cbc05f83ec59de07207094f65a815d97d5421947bdabe59ded`
- science-contract index: `938fa3a2c368af92db780b716819d4b73cae18c91351e79de24455206369efe9`
- authority impact map: `86079397e7eb398efc4abd1a9e5f683af1d1495e071c8689f241d63700d0a72b`
