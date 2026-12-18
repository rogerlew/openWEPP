# Terminal pre-full correctness review

Static: reviewed the terminal r9 bounded-May source/evidence reconciliation.
This is not final signoff because `full-terminal-r1` was still running.

## Findings

No new source or scientific blocker was found in the terminal candidate.

### Open gate, not a test failure

1. The campaign-strength full-workspace result and its post-run source/HEAD/index
   receipt are incomplete. Final bounded qualification must wait for that exact
   frozen run. The retained log currently records only startup of 3,012 tests
   with 41 tests and five binaries skipped under the full profile.

## Static reconciliation

- Terminal r9 release binary SHA-256 is
  `c335e8121984647f96bc75f0d3156927b8e74aa0122f9693549a036136fb830d`.
  Its complete release source patch SHA-256 is
  `f3deb4a15d10b2c3613cb40baac984732861b8e5dd6c62d9e7568f8b826a3a9e`.
- The May, quality, metadata and running-full source manifests bind the same
  base `a38384255d825295a3778b6e24a69c7f882cd520`, index SHA-256
  `e46354b4ab4db47fb75a57f31694bb324eef5aab79fd12bd2befb430674c5d40`,
  and 12,745-file source set.
- Independently rehashed all 18 changed tracked paths plus the V2 binary asset
  against `full-terminal-r1/source.json`: zero mismatches. This includes the
  impact-map asset binding and V2 asset SHA-256
  `5fb0c7cacfa0adea2a9a71e627d5e5fd2dd9760bc888291573f562ad0f5ea223`.
- Terminal hashes of the NG43 native owner, V2 raw preparation, publication
  validator and executor match the source identities already reviewed in the
  bounded owner, numerical and refactor reviews. No later production delta is
  hidden behind the terminal execution.
- The r9 public day is byte-identical to independently audited r8, SHA-256
  `8c04f59c5ad14ba133f033e45f1a2d05620bb4e9980eec793ad05ee674e78ddc`.
  Independent parsing confirms version 3, 48 clocks (34 cold, 14 phase), final
  snow `0.029421908169882743 kg m^-2` and
  `-1.465084826560739 J m^-2`, and combined residuals
  `-1.5928230956419043e-14 kg m^-2` and
  `5.496936239524075e-11 J m^-2`.
- r16 closed the canonical-Euler reference custody, operand, signed-pair,
  scale and intensive-age findings for both independently propagated 10 s and
  3 s arms. Exact r8/r9 output equality transfers that accepted producer-output
  comparison to r9 without rerunning a different oracle.
- Reviewer-owned V1/V2 numerical records retain the full-cover V1 failure,
  qualify only the bounded `f<=0.1` actual-May support, and close the separately
  frozen V2 order-16/order-32 receiver criterion. This supports no full-cover,
  general forcing, full-B or default claim.
- Phase/wire/all-clock and raw-daily publication refactors were independently
  reviewed at the exact terminal source hashes with no arithmetic, guard-order,
  typed-error or fixture drift.

## Ran evidence inspected

- May r9 exits zero in 16.749396 s wall / 16.705309 s user CPU and publishes
  the exact audited day.
- Identical retry exits zero and preserves result and manifest bytes.
- R3, two-phase, recooling and the now-supported late optical control exit zero;
  the analytically exterior late-cover control exits one as expected and its
  repeated attempts preserve the prior published day.
- V1, dark V2 and daylight V2 outputs remain byte-identical to their frozen
  goldens.
- Workspace format, exact-argv strict workspace/all-target Clippy, and doctests
  pass. All nine metadata/admission/anti-evasion checks pass. Source, HEAD and
  index are reported unchanged across each completed terminal run.

## Bounded disposition pending full result

If the exact frozen full run passes and its post-run receipt confirms unchanged
source/HEAD/index, no correctness requirement identified by this primary review
remains open for the unchanged-May bounded qualification. The ten inherited
dependency advisories remain explicitly unwaived adoption/release holds; they
are not converted into PASS and this package makes no release, full-B, generic
depletion or default-activation claim.
