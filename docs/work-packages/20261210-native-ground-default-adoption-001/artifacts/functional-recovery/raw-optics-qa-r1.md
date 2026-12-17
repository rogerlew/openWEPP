# Raw optics — secondary QA/evidence review r1

**Static review.** Reviewed the frozen raw-optics component and contract test,
the retained correctness r1–r3 HOLD history, r4/r5 author-run evidence, asset
custody, and the three new A0 impact-map bindings. I did not run Cargo or a
trajectory.

## Findings

No blocking QA finding in this bounded component scope.

- The engine-owned asset is private to the module, compiled with `include_bytes!`,
  and checked for fixed length, header, SHA-256, computed layout, and finite
  binary64 values before construction. The asset SHA independently matches the
  frozen authority value: `183f155...cf82d7` (9,227,603 bytes).
- The actual-LW conversion is centralized in the overflow-safe square-root
  association and used by both public entry paths. The public contract tests
  cover zero, negative/nonfinite, finite-maximum LW, strict melting-endpoint
  rejection, invalid mass/cover/material values, and the legitimate later
  angular-qualification failure for maximum finite LW.
- Stored mass nodes drive both direct and prepared projections. The angular
  guard spans all four channels; boundary and 2-D fits have full/coarse dense
  guards. Private qualification tests exercise the actual `fit_boundary` path
  with an alternating-node between-node failure rather than merely calling a
  generic threshold helper.
- The new exact-path impact-map entries bind the raw asset to NativeParam and
  module/test to NativeGround, retain CRITICAL risk and the existing hard
  invariant, and add no authority-suite/tolerance weakening. The retained A0
  first failure identifies the missing asset binding; r2 records its PASS.

## Non-blocking evidence note

`native-b-raw-optics-freeze.json` is an earlier r1 snapshot and deliberately
contains earlier source/test hashes. Current review hashes are
`raw_optics.rs` `9e2df52f...6ee12dbf` and contract test
`905984c0...a022d77af56`; future execution evidence should continue to bind
the current source/test identities rather than reusing that earlier snapshot as
current-run provenance.

**Evidence inspected (author-provided):** r4 qualification 3 PASS, r4 focused
8 PASS, r5 focused 10 PASS, r5 strict Clippy PASS, and custody A0 r2 PASS.
`git diff --check` was clean in this review.

## Verdict

**Bounded QA PASS.** No full trajectory, numerical qualification beyond the
listed guards, production coupling, full B, security, or default-adoption claim
is accepted here.
