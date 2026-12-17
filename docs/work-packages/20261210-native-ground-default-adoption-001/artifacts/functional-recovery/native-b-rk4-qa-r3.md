# RK4 temporal-support diagnostic QA r3

Reviewer: `native_recovery_qa` (secondary QA/evidence). Same bounded pre-run
reporter/test review as r2. The inspected frozen sources are solver SHA-256
`f1fe08b4c115eb495bdc90af8f1c5b5ef7686fde731d110c6f26efdec7290496`,
postprocessor SHA-256
`18d57833d68c9af008c081cce9fd78ac1b2d404c8011d56ba0b640271a85ed9d`,
and test SHA-256
`16e2d19f332e4605542eec1b10738358dfccb4934ab66ffe425655dfa673f6d4`.
`native-b-rk4-postprocess-repair-r2.log` is author-run evidence; no Cargo or
trajectory was run by this reviewer.

## Findings

- **HIGH — cumulative check lacks a reachable negative.** The current
  `cumulative chain` mutation changes a later pre/post pair and is rejected by
  `producer chain` first. It never reaches `cumulative mass reconstruction`.
  Add a chain-intact discriminator with every per-clock residual at or below
  `1e-9`, but a cumulative residual above `1e-9`, and assert the exact
  cumulative failure for its named arm.

- **MEDIUM — custody negative is not the promised content-mismatch check.**
  The only custody test gives `custody()` a missing path and accepts
  `FileNotFoundError`; it does not prove a readable, changed reference is
  rejected as `frozen custody mismatch: reference`. Add that exact case.

- **LOW — redundant/leaky reference-test statement.**
  `tempfile.mkstemp()` is called without closing its descriptor, followed by a
  blanket `except Exception: pass`, before the real reference validation. Remove
  it; it does not test a reporter path and weakens test hygiene.

## Accepted repair verification

The r2 false-positive defect is fixed for raw-only cases: they now retain the
byte-identical pinned reference and assert their intended failure strings.
Named arm/cap and clock inventory, finite/mesh/endpoint/mass/chain guards, full
baseline comparison, and both-reference calculations are materially present.
The supplied focused Python log reports the valid fixture plus 11 paths PASS,
but it cannot close the two missing negative predicates above.

## Disposition

**HOLD before the expensive three-arm batch.** This is test/evidence-only work;
it neither changes production physics nor creates an acceptance threshold.
