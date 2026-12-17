# QA review — ordinary GenericCold cap, stage 2

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** only the stage-two shared-cap correction in
`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved/solver.rs`,
SC-NATIVEGROUND-001 revision 38, and the science-contract index. This is a
pre-original-day-run review; it neither qualifies the numerical trajectory nor
authorizes default activation.

## Evidence inspected

- **Static:** `solver.rs` SHA-256
  `a61ab3af4e19673ed4f1bd0175e2d94bee322832737b5893c5926c4832b5fedd`;
  `SC-NATIVEGROUND-001.md` SHA-256
  `b9299c9086f2bbb5f333dc9c1cac7e6f28a8d3cfee428f2870115eccb8e7cf19`;
  `index.md` SHA-256
  `406294b4c5cd0be20d7312445a424d14108269cc07b7a025da59f98aae5b91b5`.
- **Static:** production uses the one
  `ORDINARY_GENERIC_COLD_STAGE_CAP_S = 225. / 256.` constant at the ordinary
  `min(soil_CFL, cap)` selection point. The test-only seam can only take a
  finite positive cap no larger than that constant; it is `#[cfg(test)]`,
  thread-local, RAII-restored, and cannot alter Arrival's 60-s path.
- **Static:** the focused tests cover the ordinary cap, CFL precedence,
  below-default GenericCold override, non-GenericCold isolation, nesting,
  unwind/thread restoration, and observed accepted/rejected support capture.
  Revision 38 and the index identify the 225/256-s change while retaining the
  explicit no-default/full-B limits.
- **Ran (supplied execution record, not rerun by this reviewer):**
  `native-b-cold-cap-r2-stage2.log` records rustfmt, four focused nextest cases
  passing (845 skipped), `clippy --tests -- -D warnings` passing, and the
  release CLI build passing. It binds the release binary SHA-256
  `f267b888250103edad2777d493c7d1284332b84c6e0d45e9bbd4161787230cab`.

## Findings

No blocking QA findings in this correction.

The shared constant removes the prior all-build-default/contract mismatch. The
test seam is narrower than production rather than a bypass: it cannot raise the
ordinary cap, is absent from non-test code, and restoration is directly tested.
The separate Arrival assertion preserves the historical 60-s control. The
contract and index accurately describe static adoption only and do not convert a
release build into runtime, causality, deployment, full-B, or default evidence.

## Non-blocking debt and remaining gates

- The supplied stage-two log is a focused command summary, not an exact-head
  full-workspace raw regression record. It cannot close full-suite, security,
  or whole-day gates.
- The unchanged-input release-profile ordinary original-day run, independent
  oracle evidence, and full regression remain required before any trajectory or
  default claim. The release binary hash proves the built artifact only; this
  review makes no behavior claim for that binary.

## Bounded disposition

**PASS — stage-two QA correction only.** The implementation/test containment is
acceptable for the planned pre-run release-profile original-day measurement.
All broader qualification and activation gates remain open.
