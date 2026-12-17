# Secondary QA — frozen NG40 integrated Rust cut r1

**Evidence class: Static.** I reviewed the immutable 11-file cut recorded in
`phase-source-freeze-r3/source.json`: base
`c1d11f02bcb91983464e073e7bbb8307a224c24c`, patch
`52a4add5924bd01f07776c6a709705fd4c8331c46b1b78d36b698314e0891ce0`,
and the listed per-file hashes. I inspected the source patch, the public
renderer/runfile dispatch, publication header/parser additions, and primary
R2's focused fix verification. The full nextest run was still running; I did
not run Cargo concurrently.

## Findings

1. **HIGH — phase results cannot yet be functionally published.**
   `crates/openwepp-hillslope-output/src/native_daily_sink.rs:861` unconditionally
   returns the typed `native_daily_v3.incomplete` error after constructing the
   prospective V3 body. `supplied_native_runfile.rs:177-181` correctly routes a
   phase result to that function, so the cut fails closed rather than exposing
   partial V3 bytes. This is a safe final guard, not a bypass, but it means this
   cut cannot satisfy a functional phase/ordinary-success claim until the
   inherited all-48 V3 body/daily/combined conservation reconstruction is
   completed and independently tested.

2. **HIGH — required current-cut gate evidence is missing.** The source
   manifest itself labels the cut `HOLD_FROZEN_FOR_CHECKS_NOT_QUALIFIED`; its
   full nextest run was still active at review time. No exact-hash completed
   evidence was supplied for V1/V2 byte preservation, V3 parser/publication
   mutations, or a nonzero-day-ordinal phase fixture. The static `None` paths
   in the V1/V2 renderer calls are encouraging but do not replace compiled
   baseline/golden and mutation evidence.

## Non-blocking debt/follow-up

- The `#[allow(unreachable_code)]` after the unconditional V3 final guard
  leaves a large public-serialization block compiled but unreachable. Keep the
  explicit fail-closed boundary while incomplete; when implementation resumes,
  remove the allowance in the same change that makes the all-48 reconstruction
  reachable and proves it through real output tests.
- The independent physical-reference and endpoint/phase comparator scopes are
  separate. Their previously recorded limits remain in force; this review does
  not accept an authentic phase result, trajectory, or publication.

## Bounded verdict

**HOLD — frozen integration is safe-fail-closed but not functionally qualified.**
No independent source bypass of the final V3 guard was found. Reuse primary R2
for its three corrected kernel scopes; retain the declared incomplete V3
reconstruction, required test/gate evidence, independent reference, full NG40
matrix, full-B, security, and default-adoption HOLDs.
