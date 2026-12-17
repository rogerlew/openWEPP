# GenericCold RK4 temporal-support diagnostic primary review r2

Reviewer: `native_recovery_correctness` (same independent primary reviewer).

**Static:** reviewed frozen `solver.rs`
`f5641b4c3d0f61466fd101f038e4261d67e47d1b4c792b09a1f3f4f95050b6a0`
and postprocessor
`78a45496b6d94b4c44860aac8d035a7e4dabd986084c4567900b7dd0716035a6`.
I inspected the supplied focused PASS log but did not run Cargo or a diagnostic
arm.

## Closed R1 findings

- The clock-10 seed now installs canonical occupied snow from the clock-9
  admitted receipt, including exact event/receipt lineage, GenericCold stage,
  M/H/age and carried cover. The seed test checks M/H/age and lineage, and each
  arm checks the first proposal pre-ground/pre-cover/pre-snow against its own
  reconstructed carried seed.
- Raw output now has exact arm/cap identity and ordered clocks 10--15.
- The reporter uses the preceding reference clock as pre-mass, calculates both
  coarse and fine comparisons, distinguishes endpoint seal kinds, reconstructs
  producer/reference denominators, reports a constant-D prediction and
  remainder, and checks each clock's `M0+P+F-L` against post-mass.
- The test-only hook, immutable equations, GenericCold-only scope, normal
  propose/bind/finish transaction and coarse-proposal support interpretation
  remain unchanged and acceptable.

## Remaining findings

### HIGH — baseline reproduction still covers only a subset of the frozen transaction

`assert_baseline_record` checks post snow M/H, post cover fraction/history and
post litter/soil enthalpies. It does not compare the raw frost, sublimation,
directional vapor energy, snow/litter LW and sensible, contact, endpoint seal
and P/H, snow age, pre-state/cover continuity, drainage/N/sigma, or other
published clock custody. A 60-s harness with wrong gross or endpoint mapping can
therefore pass the baseline control and contaminate the temporal comparison.

Compare every emitted scientific/custody field that has a retained frozen
counterpart for clocks 10--15, including endpoint and gross fields. Keep the
known producer-versus-oracle history failure as reported data rather than an
abort condition.

The seed also leaves two persistent owner custody fields at constructor
defaults: `binding=None` and `last=None`, although the real clock-10 owner was
already bound and had completed the preceding hourly request. `last_end_time_s`
currently prevents the fresh-bare shortcut and the correct request later
rebinds the candidate, so this does not explain a physical delta, but it means
the claimed exact transaction seed is incomplete and would not reject a foreign
first diagnostic request as the original owner would. Restore and assert the
frozen binding and prior hourly identity (plus both prior endpoint ID strings)
before calling the shared proposal boundary.

### HIGH — the claimed reporter selftest does not exercise reporter validation

`--selftest` calls `require(False, ...)` directly for “duplicate arm” and
“duplicate clock”; it never constructs or processes a corrupted report. It
also calls `denominator` directly rather than exercising the full row/reference
path. These checks would pass even if `main` stopped enforcing arm or clock
uniqueness. Add a small valid structured fixture and mutate it through the
actual validation/postprocessing entry point for duplicate/missing arm and
clock, nonfinite nested data, bad cap/support, endpoint inconsistency, missing
reference, and mass/cumulative reconstruction.

### MEDIUM — row validation remains incomplete

The finiteness scan sees only top-level numeric values; it ignores nested soil
enthalpies and reference values, and Python booleans also satisfy the current
numeric type test. Mesh validation does not require a strictly positive
accepted minimum or nonnegative integer counts. Endpoint seal and optional P/H
are not cross-validated, so a `positive` seal with absent mass or a Null/Zero
seal with material can enter the wrong branch. Denominator validation also
does not enforce the canonical fraction domain.

Require closed row keys/types, recursive finite non-boolean numbers, positive
ordered support no greater than the cap, nonnegative integer counts, and exact
endpoint-kind/P/H presence rules before calculation.

### MEDIUM — cumulative reconstruction is emitted but never checked

The script sums per-clock reconstructed changes but does not prove that their
ordered cumulative total equals final post-mass minus initial pre-mass, nor
does it compare cumulative carried deltas with both reference arms. Add the
frozen mass-limit predicate and report the residual, not only the sum.

### MEDIUM — inverse applicability does not guard the canonical history cap

Positive endpoints always enter the inverse diagnostic. Detect whether either
producer or reference `(pre+P)/D` reaches the canonical `1e8` cap and, if so,
emit a distinct inapplicable reason rather than a constant-D prediction. Null,
Zero, and cap paths must remain distinguishable.

### MEDIUM — report custody is incomplete

The output hashes only raw log, reference log and postprocessor. It omits the
solver source and the frozen original input/output whose seed and baseline
define the diagnostic. Bind all five identities in the final report.

## Disposition

**HOLD before the three-arm batch.** The Rust seed/arm mechanics are materially
improved, but the baseline and reporter still cannot support an attributable,
corruption-resistant measurement. No trajectory, producer, full-B,
performance, or default-adoption acceptance is implied.
