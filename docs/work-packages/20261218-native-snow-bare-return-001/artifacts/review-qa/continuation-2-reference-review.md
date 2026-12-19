# Continuation 2 independent-reference QA review

Reviewer: `/root/qa`, independent of the reference author. Scope: the frozen
R16/R20 full96 reconstruction evidence indexed by
`artifacts/continuation-2/reference/result-index.md`; no production source or
authority review.

**Static:** inspected the index, retained source/output identities, R20 full96
assembly and validators, epoch validator, and raw-prefix poison path.
**Ran:** a read-only `.venv` JSON shape/count check confirmed both arms have
98 segments spanning exactly 96 ordinals (0--95). No trajectory was rebuilt.

## Findings

1. **High — composed evidence lacks the actual all-period owner
reconstruction.** Both `full96-r20-r2-arm*.json` and the validator describe
epoch/rate-area work as pending, but those labels are not themselves the
blocker: a composed evidence set could satisfy the obligation despite a stale
label. The concrete gap is that the retained chronology/system folds do not
reconstruct every physical owner period from raw operands. The required
composition is: retained raw resolved prefix and R16 owner extracts (including
all 42 extracts), the separate resolved clock-52 prefix, its joint/S=0/bare
handoff, and the bare prefix/tail through clock 95, with day-one, day-two and
two-day uncancelled owner folds. The existing two-day folds and 98-segment/96-
ordinal chronology are useful partial evidence, not a substitute for those
ownerwise operands.

2. **High — owner-energy/soil-face validation currently covers only the
clock-52 handoff.** `validate-owner-epochs-r20.source.py` selects the sole
`clock52-zero-duration-contact`, reads `wet["rows"][0]`, and labels its own
output `PASS_OWNER_EPOCH_52_ONLY`. It does correctly check the separate →
joint → S=0 → bare handoff, uncancelled common/bare energy and ten soil faces
at that event. It does not cover the retained R16 owner extracts, ordinary
resolved prefix, or bare prefix/tail periods. Required evidence is an all-
period owner/face reconstruction composed with the raw extract/prefix/tail
sources, then day-one/day-two/two-day uncancelled closure. Retain the clock-52
specialized validator as a distinct event proof.

3. **High — the owner-epoch receipt does not identify the source that was
actually executed.** The index records the R2 wrapper hash
`d8d644…`, but `owner-epochs-r2.stdout` reports source SHA
`27e6f6…`, the R1 file. This happens because the R2 wrapper imports and calls
`r1.main()`, whose self-hash is emitted. The R2 drainage-energy override may
have executed, but the receipt cannot prove it from its declared identity.
Correct the wrapper/receipt to emit both wrapper and imported-base hashes (and
the effective override identity), then rerun this cheap validator before using
its result as R2 evidence.

4. **High — the record does not establish whether the one rate/area poison
represents every relevant ingestion path.**
`validate-full96-r20-raw-prefix-r3.source.py:first()` selects only
`rows_by_producer_profile_arm["10"][0]["accepted_step_trace"][0]`; R5 routes
that one prefix through an arm-10 assembly. A representative wrong-area/rate
mutation may be sufficient when both arms and all relevant operand families
use the same validator/ingestion path; exhaustive mutation of every field is
not required. The missing evidence is a demonstrated path map showing that
coverage, or one same-validator representative poison for each distinct raw
prefix, R16-owner, and bare-tail ingestion path. Retain duplicate-contact
poison through the same event validator. Without that mapping, describe the
current result accurately as prefix-path evidence rather than all-96 raw-gross
assurance.

## Non-blocking evidence noted

- No inspected R20 source references a production checkpoint, Direct frame,
  CLI output, or published state seed. The retained independent-input and
  R16-contact dependencies still need the corrected provenance binding above.
- The raw-prefix unit guard now applies `1e-9` to mass-labelled components and
  `1e-6` to energy components; that correction is appropriate but does not
  broaden its one-prefix poison scope.

## Verdict

**HOLD — no acceptance of the full96 independent physical proof.** The event
epoch and system-fold material is useful and recoverable, but the exact output
statuses, epoch-only coverage, source-identity mismatch and narrow poison
coverage are concrete remaining evidence gaps. No production change is implied
by this review.

## V5 final scientific-owner-proof addendum

Reviewer: `/root/qa`, independent of the calculation author. Scope: the
quarantined-predecessor-excluding V5 evidence index at
`artifacts/continuation-2/scientific-owner-proof/RESULT-INDEX.md`.

**Ran:** independently invoked `replay_frozen_v5.py` into the fresh reviewer
directory `artifacts/review-qa/v5-replay-qa` (exit 0). Both arms reconstructed
927 normalized records and the replay executed all 34 poisons, all rejected;
the epoch fold replay passed 11 applicable folds per arm. **Static:** inspected
the frozen source/import/input identities, raw mapping, source restrictions,
period folds and poison implementation. No Cargo or production workflow ran.

### Findings

No blocking QA finding in the V5 scientific-owner-proof scope.

- Both replayed arms have all 96 history rows and clock ordinals 0--95; clock
  52 preserves the ordered `resolved`, `projection`, `joint_ingress`, `joint`,
  `retirement`, `bare` sequence. Day 1, day 2 and two-day owner telescopes
  retain 49 owner keys and the reported maximum owner-period energy residual
  is `2.848556331924712e-7 J m^-2`, within the unchanged `1e-6 J m^-2`
  criterion. Mass/time limits remain `1e-9 kg m^-2` and `1e-6 s`.
- The epoch fold partitions cover separate snow/litter, joint, ordinary bare
  litter, and the two ownership transactions. They recompute endpoint folds
  from original signed terms and gross absolute scales, not local residual
  sums. Soil faces are correctly represented as one shared raw face with
  paired opposite owner signs; the per-owner endpoint equations prevent a
  netted-face pass.
- The V5 premeasurement identities bind the original prefix, R16 raw/event,
  projection, modeled input and both R20 tail paths. The replayed source and
  input hashes match the frozen identities. No inspected mapping reads a
  production output, checkpoint, Direct frame or published-state seed.
- Static source checks support the zero-soil-phase restriction for these
  retained trajectories: the prefix guards stage soil ice/temperature,
  daylight/phase providers reject non-warm soil, and V5 separately requires
  warm owner endpoints. This is correctly limited to source-restricted input
  trajectories, not generalized to future colder cases.
- The 34 actual poison executions exercise raw rate, duration, area, history,
  face, event, transaction and chronology paths. The two equal opposing
  perturbations are rejected by normalized individual-gross comparison rather
  than raw closure, which is the necessary non-tautological distinction; digest
  identity is used only for custody, not as physical proof.

### Bounded verdict

**PASS for the independent V5 scientific-owner reconstruction/evidence scope.**
This resolves the earlier R20 all-period owner-proof and wrapper-identity
gaps for the frozen V5 evidence. It is not a production comparison or package
acceptance: complete gross/phase/history comparison against production remains
pending as recorded by the package.
