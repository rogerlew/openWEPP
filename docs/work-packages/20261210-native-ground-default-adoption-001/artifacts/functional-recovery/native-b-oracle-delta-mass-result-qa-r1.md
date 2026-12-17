# QA result review — delta-mass prescribed-cold reference protocol

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** the one prospectively required current full-oracle comparison and the
one independently carried 10-s/3-s delta-mass pair, against the frozen supplied
output. This does not review a production change or qualify the broader cold
domain.

## Findings

No blocking QA finding in the executed bounded protocol.

**Ran (supplied execution records, independently inspected):**

- `native-b-cold-cap-oracle-delta-r1-execution.json` binds the current oracle
  `f3b5d205725aeccbcfc5c8d9a9a93e10972115d45b7ec6d36c9d8a8e566afc94`,
  frozen manifest `973f21a6765c8545d07a3f4039d1dce5744d0ecd066592d2d39ce4f2103e333f`,
  and supplied producer output
  `b984bfe3f74e14fe489f34354a20d4add22dd368817effc86d334450eb685422`.
  The full oracle exited 0 in 44.334 s. Its raw result is `PASS`, has no failed
  predicates, and covers 38 occupied clocks (10 through 47).
- `native-b-cold-cap-carried-delta-r1-execution.json` binds the same oracle,
  manifest, output, and independently carried-wrapper SHA
  `6ae9e527446c6e26d0b41d472a9b46e5a066de9d8e66372d16823b61a8b58869`.
  It exited 0 in 49.644 s. Both 10-s and 3-s arms have 38 carried occupied
  records, `producer_comparison_result: PASS`, and no producer failures.
- The carried pair reports history refinement `PASS`; its worst difference is
  clock 19, `-5.820766091346741e-11 kg m^-2`, strictly within the unchanged
  `1e-9 kg m^-2` threshold. There is no failed predicate or hidden widening.
- Reported accepted-step/nfev totals are 7,046/84,640 for the 10-s arm and
  22,959/275,584 for the 3-s arm. Observed translated-scale bounds remain near
  the fixed absolute tolerance (`1e-14` through `1.0002958777126748e-14`);
  absolute-coordinate bounds are retained separately
  (`1.1078014870299937e-14` through `1.4904739978172885e-14`). This is the
  promised evidence of changed coordinate scaling, not a claim of identical
  grids.
- Maximum per-clock solved-minus-gross-fold magnitude is
  `1.734723475976807e-18 kg m^-2` in each arm. Final cumulative discrepancies
  are `-3.469446951953614e-18` (10-s) and `0.0` (3-s), retaining the fold as an
  independent diagnostic rather than resetting it from the solved state.

## Non-blocking debt and remaining gates

- This qualifies only the bounded prescribed occupied cold day represented by
  the immutable output/manifest above. It does not cover daylight, phase
  transition/disappearance, a general cold domain, performance, security, or
  default activation.
- The retained earlier absolute-coordinate failed pair remains historical
  evidence; this result demonstrates the approved coordinate correction under
  the one-run protocol, not a universal reference-method claim.
- The already recorded 2,936-pass/40-skip production suite is unchanged;
  nothing here substitutes for future exact-head gates if production changes.

## Bounded disposition

**PASS — ordinary prescribed-cold full-day reference milestone.** The required
full oracle and independently carried pair both satisfy their frozen predicates
on immutable source/input/output custody. All broader qualification and default
HOLDs remain in force.
