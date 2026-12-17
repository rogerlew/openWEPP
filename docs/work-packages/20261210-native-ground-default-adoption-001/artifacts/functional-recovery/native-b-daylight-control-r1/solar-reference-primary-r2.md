# Solar reference primary correctness review R2

**Reviewer:** `/root/native_recovery_correctness` (same independent primary reviewer)  
**Evidence class:** Static same-reviewer fix verification plus read-only artifact comparison; no generator, Cargo, Rust, or trajectory execution.  
**Scope:** Only the three findings in `solar-reference-primary-r1.md`; unchanged canonical optical-method acceptance is reused.

Reviewed identities:

- corrected generator: `f2f6dd7c952b63db0423cb6db9edcc92666748e8fac1266d5673bdfc462ee9e2`
- corrected r5 reference: `7ecaf3e806403ec134442c654e82c7ddf0884e9599506dbe9bcaeceedace6268`
- supplied r5 log: `d4370632dd5651800c5484e1aa06e3f1ccc81699dab3cd5417cca3b118123f35`
- preserved r4 generator: `2661e75700f0787c8f4223ef22ddcaf2b79a622880197edda469ddc9e0ec53c5`

## Findings and fix verification

No remaining finding in the assigned reference scope.

- **R1 HIGH exact-cosine custody: closed.** The corrected `cosine()` uses one ordered Neumaier sum and one ordered squared sum across the entire hour, matching `radiation.rs`; the half-clock mask remains independent. The regenerated artifact changes exactly the six previously identified one-ULP cosine values. Hour 0 is now `0x3fd9ef36ae9dc112`; the rejected per-half fold is retained as a negative witness at `...113`, and a one-ULP mutation is explicitly rejected.
- **R1 MEDIUM response passivity: closed.** Before encoding, every coefficient of each full, equal-split, and unequal-split matrix must be finite and nonnegative across all 540 response cases. A separate read-only scan of r5 found 6,480/6,480 encoded coefficients finite and nonnegative.
- **R1 LOW finite-domain negatives: closed.** `response()` and `boundary()` now require every input finite. The retained negative matrix includes typed rejection of nonfinite optics and nonfinite boundary incidence in addition to the previous domain and denominator cases.

The diff from the preserved r4 source changes only these guards, exact geometry fold/custody controls, and negatives. Raw decoding, normalization, `mp.expm`, canonical join, face/integral equations, vector inventory, 70/100-digit comparison, and all frozen physical tolerances are unchanged.

## Residual risk and missing evidence

This accepts only the independent reference. Rust 2-ULP comparison, exact normalization, production guards/closures, lint/security, performance, full-day trajectory, phase support, full B, and default adoption remain separate and HOLD.

## Verdict

**Bounded PASS for `solar-reference-r5.json` as the independent solar component oracle.** It may be used for the reviewed Rust slab comparator under the prospectively frozen 2-ULP protocol. This is not Rust integration, production daylight, trajectory, or default qualification.
