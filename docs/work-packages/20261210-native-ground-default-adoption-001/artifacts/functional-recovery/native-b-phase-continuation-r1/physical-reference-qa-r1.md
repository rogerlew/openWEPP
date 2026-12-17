# Secondary QA — NG40 physical-reference driver r1

**Evidence class: Static.** I inspected
`native_b_phase_reference.py` SHA-256
`aecba01d556a05974356700b5e998ecb1a9a83a9a02326f646850b8924d28f0f`,
`native_b_phase_reference_selfcheck.py`
`d88b2dfd5c8d2548953ec291e62eb30de67fda1d1612c4d67186a504aba2eb6a`,
V3 audit `a190f89335b8f988f9e3655274feafe60939cd68a969de76ef1f9060c63b4ea0`,
and the supplied selfcheck logs. I did not run a physical trajectory or
production code. Primary R1's six HIGH physics/assembly/audit findings remain
open and are not duplicated below.

## Findings

1. **HIGH — `phase-reference-selfcheck-r2.log` is not evidence for the
   assigned source cut.** Its recorded hashes are reference
   `a0f1e4e6…`, selfcheck `8057efe5…`, and audit `a190f893…`, whereas the
   assigned reference and selfcheck hashes are `aecba01d…` and `d88b2dfd…`.
   Its JSON also says `"controls":3`, while the current selfcheck prints five.
   Therefore its PASS cannot substantiate the current driver, fixture paths, or
   negative controls. Preserve the log as prior evidence, then execute and
   retain a new exact-hash selfcheck before using any PASS claim.

2. **HIGH — `native_b_phase_reference_selfcheck.py:43-61` uses purportedly
   immutable external fixtures without content custody.** The test opens the
   full-May control, thermal NPZ, and an accepted daylight day JSON by relative
   path, but records neither their SHA-256 values nor their binding/manifest
   identities. A replacement of any fixture can change the alleged real
   raw-basis/clock-34 check while still passing. Bind every external fixture to
   frozen content hashes and verify its run/day/clock/request identity before
   extracting the point; retain those identities in the execution record.

3. **MEDIUM — `native_b_phase_reference_selfcheck.py:25-71` is too narrow to
   support its V3-audit/fixture prose after the primary repair.** It exercises a
   skeletal phase clock and three rejection paths, but does not execute a full
   closed V3 sink or demonstrate rejection of a malformed external fixture.
   Once the primary's complete V3 validator and assembly corrections land, add
   a valid complete sink fixture plus one-field mutations that prove closed
   header, identity, phase/onset timing, receipt/cover/ground/radiation joins,
   and ordered daily aggregates are actually reached. This complements rather
   than repeats the primary's required validator implementation.

## Non-blocking scope limits

No physical phase RHS, producer V3 comparator, immutable execution manifest,
10/3 trajectory pair, or production phase path was accepted. In particular,
the current `trajectory:"NOT_RUN"` output must not be represented as a
reference result.

## Bounded verdict

**HOLD — physical-reference QA/evidence readiness.** Address the primary's
six HIGH source defects and the stale evidence plus fixture-custody findings
above, then return one exact-source selfcheck/evidence packet for same-review.
