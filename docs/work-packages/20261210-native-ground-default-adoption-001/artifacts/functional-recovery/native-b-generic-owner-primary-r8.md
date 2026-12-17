# Generic cold owner/audit — primary V2 contact-aware closure review R8

Static plus supplied execution evidence: bounded review of the frozen production
correction for V2 contact-aware daily audit. I inspected the production portions
of the exact files and retained logs. A writer was adding only `cfg(test)` evidence
in the same files, so this verdict does not pre-accept those evolving tests. I did
not run Cargo or the frozen physical control.

Reviewed source SHA-256 identities at inspection:

- `direct_runtime/00_core_frames.rs` — `3a1981b57b16b45c5752b196a7e4762480ec88ee51fc11a8cc32a55e87235cb2`
- `direct_runtime/03_executor.rs` — `3878420b88e77ea40ef750fd028922b394463dbbdd0b98228879dbadd6387e2c`
- `native_ground.rs` — `dcf0a9261c9b3b661d440d23c949470757a3dcfc17df91a3b1e7d5fe9ae33089`

Retained evidence inspected:

- `native-b-v2-audit-v1guard-r1.log` — `9ab680dc747e5384f1b08d638e12cbe54a22b7154a6d594cab9ef1bce35b89b1`, one test PASS.
- `native-b-v2-audit-negatives-r1.log` — `5b8275d000cc8df5d2154ade3394eb61ea18e42fd5c2bd5892275a42bf522a2b`, one test PASS.
- `native-b-v2-audit-warm-r3.log` — `6eef65e6f88147ed588a55ecdd69c554495ffde00957df6d6a6039c48123600e`, one test PASS.
- `native-b-v2-audit-occupied-r4.log` — `8b92bc72135093c877fb57cc1d2e0fb7f1cdb1d8a2737ce8145c74248f2ce773`, one occupied test PASS.

## Findings

No production correctness blocker was found in the bounded V2 contact-aware
closure correction.

## Static verification

- V2 audit grammar is selected by a private `NativeDailyAuditMode::V2Cold`
  supplied only by the admitted executor branch. It is not inferred from a
  nonzero flux or auxiliary IDs. V1 rejects any retained cold records/IDs, while
  V2 requires exactly 48 records and 96 regenerated interval/proposal IDs.
- The inventory retains the complete immutable 48-clock records, regenerates the
  96 IDs and requires exact equality with the retained ID sequence, nonzero and
  unique values, and disjointness from all hourly request IDs. The lane commit
  repeats this proof and requires V2 mode to agree with the installed owner run
  seal before any lane field is replaced.
- For every hour, both retained records must equal the hourly request, use global
  ordinal `48*day + 2*hour` and its successor, retain exact 1800-s chronology,
  and chain hourly thermal pre -> clock 0 post/clock 1 pre -> hourly thermal post.
  The joined receipt's contact must bit-equal the ordered binary64 `c0+c1`.
- Each half-clock ground receipt is independently passed through the canonical
  `thermal_closure` before the joined hourly receipt is checked. The V2 hourly
  receipt then uses the same closure arithmetic and tolerances. This prevents
  opposite-signed detailed contacts from hiding a bad half-clock through a zero
  aggregate.
- The public V1 `closure` retains its exact nonzero-contact rejection. Its
  contact-aware arithmetic was only made crate-visible; formulas, operand order,
  thresholds, and error behavior are unchanged.
- Daily ground energy adds the ordered detailed contact aggregate exactly once.
  Its scale adds `abs(c0)+abs(c1)` for every hour and does not add `abs(c0+c1)` a
  second time. This is the required ground side of the later combined ground+
  snow cancellation and preserves uncancelled operands.
- The construction-time daily reconstruction and the cloned inventory
  reconstruction at lane commit use the same retained records and mode proof.
  A late audit error therefore occurs before lane replacement; the outer daily
  transaction still restores the complete caller frame.

## Residual risk and missing tests

- The supplied negative test covers missing records, displaced records, and a
  contact mutation; the V1 guard, warm V2 path, and an occupied V2 path also pass.
- Still required before closing the owner/audit evidence gate: a constructed pair
  of nonzero opposite-signed half-clock contacts whose ordered aggregate is zero,
  proving V2 selection does not fall back to the V1 bare guard and the scale keeps
  both absolute operands; a late inventory/audit failure proving complete frame
  rollback and retry; and the full occupied runner bridge with independent
  contact, state-chain, phase, hydraulic edge, and caloric reconstruction.
- The original frozen control remains unrun. Strict lint, connected regression,
  sink reconstruction, performance, full B, and default adoption remain separate.

## Verdict

**Static PASS for the frozen production V2 contact-aware audit mechanism; evidence
HOLD for the explicitly pending opposing-contact, frame-atomicity, and full bridge
tests.** The original `snow contact on bare receipt` source blocker is corrected
without weakening V1 or changing physics/tolerances. This is not physical control,
full-B, or default-adoption approval.

## Bounded follow-up — V1 expression and occupied bridge

Static plus supplied execution evidence: the reviewed `00_core_frames.rs` narrow
expression correction was
`cba18c02191e22014e2e338ceab6e830aa4ad8fd060560caaaed9d5f9e0abb80`.
`native-b-v2-audit-occupied-full-r4.log` is
`60eea546d4f71a2addfc81925b2b12c51de7473a841e251891b91e0e5aa71e8b`
and reports the full occupied runner test PASS in 51.020 s. I did not rerun it.

The residual fix is correct. It reconstructs the complete historical V1 energy
residual first and returns that value directly for V1; only V2 evaluates
`R_H,V1 + snow_contact`. This matches the canonical V2 definition and removes
the unconditional `+0` that could alter V1 signed-zero/bit behavior. Contact
scale, thresholds, physical operands, and the V1 nonzero-contact guard are
unchanged.

The occupied bridge test now uses the correct thawed-domain discriminator. Every
stored soil phase is warm, entirely liquid, and has exact positive-zero ice. It
requires nonzero liquid movement between thermal and transport states, nonzero
hydraulic edges while snow cover is present, and nonzero stored thermal-energy
change. It independently pairs every gross edge with its caloric receipt,
reconstructs donor/receiver mass and enthalpy postings, and checks the resulting
transport state within the existing absolute limits. This closes the owner R3
phase/hydraulic bridge evidence item for the supported thawed fixture. It does
not claim soil melt, refreeze, or another unsupported phase transition; those
remain full-B work.

### Current evidence HOLD

Two focused tests are still required before this audit checkpoint is fully
closed:

1. A coherent positive pair of nonzero opposite-signed half-clock contacts with
   zero ordered aggregate, proving V2 remains selected, the residual receives
   the aggregate once, and the scale retains both absolute operands. The current
   cancelling-contact mutation is intentionally inconsistent with its half-clock
   states and proves rejection; it is not this positive vector.
2. A dedicated late V2 inventory/audit failure proving the complete caller frame
   is unchanged and a corrected retry equals an uninterrupted control.

**Updated disposition: production source, V1 residual ordering, and the occupied
thawed hydraulic bridge PASS; HOLD only for the two focused audit tests above.**
The original frozen physical control, full-B melt/refreeze, full regression,
performance, and default adoption remain open.

### Signed-zero requirement adjudication

The separate local signed-zero instrumentation test is not required. Static
dataflow shows `energy_residual` is used only in a finiteness check and an
`energy_residual.abs()` threshold comparison. It is never copied into
`DirectNativeDailyClosure`, serialized, exposed by an accessor, or used by a
sign-sensitive branch; on success the stored closure is the operand aggregate
`c`, not the residual. Positive and negative zero therefore have identical
observable behavior at this local value.

The source still correctly preserves the historical V1 expression by avoiding
the V2 addition altogether. Exact V1 public-byte preservation remains governed
by the required frozen V1 byte golden, which is still pending and is not waived
by this dataflow adjudication.

**Corrected evidence disposition: HOLD only for the coherent positive opposing-
contact vector and the dedicated late-audit rollback/retry test.**

## Final focused-test verification

Static plus supplied execution evidence. The final frozen source hashes are:

- `03_executor.rs`:
  `b72d74c69bf86ceeff66ed900f21b27a943f45700695927541a4cbb62481ea48`;
- `00_core_frames.rs`:
  `cba18c02191e22014e2e338ceab6e830aa4ad8fd060560caaaed9d5f9e0abb80`;
- runner `supplied_native.rs`:
  `e19e36ae8918115ecafbc453e05ce33b7752afe00f10c7ded532a1b3ea59cf8d`.

`native-b-v2-audit-tests-r2.log` is
`8014ab3a866fcf55a5c04f7cf41fa4976debb7f924899725b0f2592d3324dba2`
and reports both focused tests PASS. I did not rerun them.

The positive contact test is discriminating. It starts from a complete V2
candidate with 48 retained records, assigns exact `+1` and `-1 J m^-2` contacts
to the first pair, changes the intermediate litter endpoint consistently, and
checks both canonical half-clock closures before the daily reconstruction. The
hourly aggregate remains bit-equal to the immutable zero aggregate, so the pass
proves that detailed V2 records remain authoritative even when their signed
contact sum cancels. The private scale is not observable through a production
accessor, but the reviewed production loop adds `first.abs() + second.abs()` for
every pair; it cannot cancel. Together with the existing sink-scale regression,
no production instrumentation or duplicate scale helper is needed.

The atomicity test constructs a sealed V2 candidate, corrupts only the final
hour's longwave receipt, and receives the exact typed late-audit error
`NativeGroundAdmission(Conservation("native ground uncancelled closure"))`.
It compares the complete run frame with its pre-attempt clone, then commits a
fresh valid candidate and proves the resulting frame equals an uninterrupted
control. This closes the required late-failure rollback/retry evidence without
weakening the audit or changing tolerances.

The current `native-b-v2-audit-occupied-full-r4.log` is
`e2c49a15fd914cb1614fbc41585e058998b908dbe7dbb293ae4463c5674ace76`
and reports the occupied bridge PASS in 50.759 s. This file replaced the earlier
same-path 51.020 s log cited above; that earlier byte sequence is no longer
available at the path, so the current hash and timing are the binding evidence.

**Final bounded disposition: PASS for the frozen V2 contact-aware daily audit,
the coherent opposing-contact case, late-audit frame atomicity/retry, and the
supported thawed occupied hydraulic bridge.** The frozen V1 public-byte golden,
original physical control, full regression, performance qualification, full-B
melt/refreeze, and default adoption remain outside this disposition and open.
