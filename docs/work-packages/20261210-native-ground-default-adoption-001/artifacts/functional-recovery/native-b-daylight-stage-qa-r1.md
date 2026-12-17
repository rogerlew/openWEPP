# QA review — prospective ordinary daylight stage

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** only the prospective SC-NATIVEGROUND revision 39 / SC-NATIVEPARAM
revision 19 authority, the corrected r2 assumed daylight input, and the
preimplementation expected-red test. No production positive-SW implementation
or CLI result is accepted.

## Findings

### HIGH — missing durable r2 control-allocation test

`SC-NATIVEPARAM-001.md` revision 19 requires contract-derived proof of the
fixed daylight counts/allocation. The existing changed test in
`crates/openwepp-hillslope-orchestrator/src/native_ground/resolved.rs:2189`
only exercises one full-illumination `Q` vector at an explicit radiation hour.
Existing `radiation.rs` tests cover generic dark/sunrise/full masks and per-band
energy, but no test or retained selfcheck binds the actual r2 input to its frozen
original and asserts its complete allocation schedule.

Required before the corrected preimplementation CLI run: a read-only,
source-bound fixture selfcheck that asserts the original SHA-256
`a16502c784db2123f97606e0d27908019e3c6f55720619516039442eb46a7f22`,
r2 SHA-256
`366715485fc3cc411b97d5bcaab53e68467ba1cd4f1b5bae3cd63008d932ee72`,
exactly 48 changed SW leaves and no changed physical non-SW leaves, the four
`Q` components and ordering, hours 6--12 dark, hour 13 `Q/2`, hours 14--24
`Q`, and per-band two-clock hourly-energy preservation. It must reject a wrong
count, wrong band, sunrise doubling, or mutation outside the allowed leaves.

### LOW — misleading UTC fixture comment

`resolved.rs:2207` says the fixture's clock identity is UTC hour 0. The test
fixture identity is only relative seconds `0..3600`; UTC 0 comes exclusively
from the separately supplied `NativeGroundRadiationInput`. Amend the comment to
avoid implying an untrue chronology binding. The test setup itself is valid for
its current expected-red purpose.

## Static evidence inspected

- The r2 input differs from the immutable original only in 48 physical SW
  leaves plus two provenance fields. Its allocation is correct on manual
  inspection: request/hour 13 is `Q/2`, hours 14--24 are `Q`, and the other
  hours 6--12 are zero; `Q` is the stated row-14 four-band tuple. This manual
  result is not a durable replacement for the required negative selfcheck.
- `case.run` points to r2; the r1 run file/input and its failed CLI record are
  retained. The r1 failure is accurately labeled a placement/construction
  defect, not positive-SW runtime evidence.
- `contract-red-r2-final.log` is a genuine expected red (one selected test,
  exit 100) at the current `Unsupported("occupied generic cold shortwave")`
  guard. It correctly proves the old implementation does not yet reach a
  successful optical handoff. It does not implement or qualify the future slab.
- Revision 39 remains prospective and explicitly preserves no fallback,
  no selector, atomic failure, and full-B/default HOLD. The current corrected
  BEI row uses `active` status with `unpromoted-binding` classification and
  `dual-review-required`, which is semantically non-promoting; the affected
  exposure rerun was not available to this review.

## Bounded disposition

**HOLD — do not consume the one corrected preimplementation CLI run yet.**
Close the two concrete items above, retain the original red evidence, and rerun
the affected authority/exposure check after the BEI correction. This is not a
production, numerical, full-B, security, or default acceptance.

## Same-review fix verification

**Static:** `control_selfcheck.py` SHA-256
`f8121ecbe0ba27f1e903b41232ef86a7569e115f032fc0f8bea544901e9d669d`
pins the original/r2/point-source bytes, derives the full 24-hour masks
independently at both 16 and 4 samples per second, and checks the declarative
allocation/count table. It proves exactly 48 physical SW leaf changes, restores
each allowed leaf before asserting every other physical field equals the frozen
original, and retains per-band two-clock energy. Its five negative controls
exercise dark placement, non-SW mutation, swapped bands, sunrise doubling, and
wrong illuminated count.

**Ran (supplied execution evidence, inspected):**
`control-selfcheck-r1-execution.json` records the check above from
`2026-12-17T10:26:53.888907+00:00` to
`2026-12-17T10:26:55.221317+00:00`, exit 0. The raw result records the expected
0/1/2 clock masks for all 24 hours and all five negative controls. The corrected
UTC comment now accurately says UTC comes from the explicit radiation input.
`stage1-ng-exposure-r2-execution.json` records strict NG exposure exit 0, and
its raw log reports 24 fully consolidated rows.

**Fix verification:** PASS. The preceding HOLD is closed for authority adoption
and exactly one corrected, frozen r2 preimplementation CLI run. Retain the
expected-red evidence and do not infer any production, numerical, full-B,
security, or default acceptance.

## Same-review NG39 operand-definition verification

**Static:** SC-NATIVEGROUND-001 SHA-256
`de9c39a12f453dc2a0fef8965281553502dacdb01f64d9803b15d23aadb9f519`
now defines the canonical ordered four-field positive-SW tuple, finite
tile-horizontal `W m^-2` inputs, full-1800-s integration to ledger energy, and
receiver-oriented signs. Snow SW is explicitly nonnegative/passive; both LW
terms and the litter SW change remain signed; bare plus the litter SW change is
required nonnegative. The text prohibits clipping, normalization, fallback, or
substitution, preserving fail-closed custody. The BEI covers the resolved,
radiation, raw-optics, and solver implementation surfaces while retaining
`active`/`unpromoted-binding`/`dual-review-required` status.

**Fix verification:** PASS. This closes the affected units/domain/custody/BEI
definition finding. All prior prospective, CLI, full-B, security, and default
limits remain unchanged.
