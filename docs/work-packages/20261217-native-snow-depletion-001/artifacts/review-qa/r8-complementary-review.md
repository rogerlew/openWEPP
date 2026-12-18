# Complementary QA review — r8 stable evidence

Reviewer: `/root/qa` (independent QA/evidence scope).  Reviewed 2026-12-18
UTC.  Static evidence inspection; no commands were executed by this reviewer.

## Findings

- **BLOCKER — full correctness is not green.** `full-geometry-r1` completed
  3009/3011 with two failures: the public thermal-domain test retains the old
  covered-mass expectation, and the old late-optical negative expects a custody
  failure although that fixture now has in-domain `f <= .1`.  It is historical
  evidence for the frozen geometry source only and does not satisfy the required
  terminal full run.
- **BLOCKER — current r8 source is not the executed r8 source.** The r8 manifest
  records `native_ground.rs` SHA-256
  `4c238ca92e2eca01c35b93652cffae4d547a9af7de264d24c85c20777d044519` and
  `SC-NATIVEGROUND-001` SHA-256
  `dca6fc1b643933a56f235745b90ffe22a3d0ebee2c2c905e1a30805064c76ca9`.
  Current hashes differ following the SWE-cache/owner follow-up.  R8 CLI success
  cannot qualify the terminal source; rerun current terminal workflow and gates
  after the publication writer freezes it.
- **PENDING — quality gates.** `quality-geometry-r1` did not run because the
  shared Cargo target was owned by the concurrent full run.  Fresh serial fmt,
  strict Clippy, and doctests remain required on the final exact source.  The
  package retains strict Clippy debt as an adoption/release hold.

## Verified evidence

- Frozen r8 uses the unchanged May control SHA-256
  `9a773f115f1bbcb29792cc7000202840237a7c19542e990a90705c07139f2a75` and
  completed CLI with exit 0 in 17.813 s, publishing one V3 day plus manifest.
  Its post-run manifest reports unchanged HEAD/index.
- The independent daily operand audit is explicit about its limited role and
  passes all five mutations.  Retry preserves both native files byte-identically.
- Compatibility evidence preserves V1 day 2 and dark/daylight V2 golden bytes.
  R3, two-phase, and recooling complete.  The old late-failure fixture now
  succeeds, correctly retained as an expected-failure mismatch rather than a
  pass; the corrected P2 late-negative exits 1 twice and preserves exactly the
  prior positive day with no orphan.
- The `.1` numerical cover upper bound is consistently guarded; tests reject
  `.1.next_up()` in raw optical preparation and slab geometry, while accepting
  `4.next_down()` under V2 support.
- Primary independent spectral evidence records PASS only for its stated
  order-16/order-32 f=.1 receiver rectangle.  It is not treated here as a
  trajectory or closure substitute.

## Correction

The earlier QA concern treating the NP16 `.04` channel constants as a cover
bound was retracted.  They are the documented floor reflectivity/emissivity
terms, not `f`.

## Verdict

**HOLD.** Recheck only changed terminal-source claims after the publication
writer freezes, including full correctness, serial quality gates, terminal May
workflow/readback/retry, and same-reviewer verification of fixes.

## Terminal follow-up — 2026-12-18 UTC

**Static:** reviewed the current create-only publication/recovery implementation
in `supplied_native_publication.rs`, including staged `fsync`, hard-link
installation, exact-retry validation, identity-checked rollback, and tests for
manifest failure, orphan/conflict, raced replacement, and retry.  The focused
terminal selection later reported 35/35 passing.  No distinct publication
rollback defect was found in this bounded static scope.

**Ran evidence inspected:** strict workspace Clippy is PASS in
`root-raw-lint/clippy-stages-r3.log`; r16 primary reference verification closes
the previously missing exact custody, signed operand, scale, zero-branch, and
intensive-age records.  This reviewer did not rerun either workflow.

**Remaining blockers:** neither focused success nor static review replaces a
fresh exact-final May/Direct/public-reader/retry run, serial format/doctest,
and full-workspace regression after the publication/raw-delta source is frozen.
The r8 evidence is not terminal identity evidence because subsequent source
changes are present.  The publication-validator module is substantial in total
(6,241 lines including tests), but the prior characterization of a single
approximately 3,900-line grammar function was stale: phase-body and raw-ground
daily validation are now named helpers.  Continued module-size monitoring is
reasonable maintenance follow-up; no decomposition finding is raised here.

## Terminal r9 workflow/readback review — 2026-12-18 UTC

**Ran evidence inspected:** r9 CLI exits 0 and its frozen source hashes match
the still-running `full-terminal-r1` source for the publication, native-ground,
raw-optics, and V2 asset surfaces. Its public May day is byte-identical to r8
(`8c04f59c...e78ddc`), retaining unchanged control digest
`9a773f...2f9a75`. A retry preserves both day JSON and manifest bytes.

The five terminal functional controls retain expected exits. The former late
optical input is correctly recategorized as supported positive control; the
separately corrected P2 late-negative exits 1 twice, preserves the prior day
exactly, and leaves no orphan. V1 and dark/daylight V2 outputs match frozen
golden hashes. Terminal format, strict Clippy, doctests, A0 admission,
anti-evasion, exposure, and unit checks all report PASS with unchanged HEAD/index.

**Static recovery check:** gzip and bytecode custody artifacts match recorded
SHA-256 values; the README provides hash-checked lossless recovery and does not
promote cached bytecode as portable scientific evidence.

**Pending only:** `full-terminal-r1` is still executing. Do not issue final QA
PASS until its terminal result and post-run source verification are retained.

## Proposed publication inventory check — 2026-12-18 UTC

**Static:** `publication-inventory.json` is deliberately marked
`PROPOSED_BEFORE_FULL_COMPLETION`, scopes itself to selection rather than staging
or deletion, and requires regeneration after validation and reviews. It lists 788
files, including 36 hash-addressed local-retention artifacts with explicit
rebuild/retention reasons. The terminal r9 workflow, quality/metadata receipts,
V2 basis, corrected P2 fixture, and r13 gzip/r15 bytecode-custody records are
selected; the captured r9 ELF is correctly local-only rather than portable
publication evidence. No material recovery or fixture-custody gap was found.

**Pending:** regenerate the inventory only after the full receipt and final
reviews; its current proposed status must not be represented as final release
selection.

## Full-terminal-r1 correction review — 2026-12-18 UTC

**Finding resolved by test-only correction:** `full-terminal-r1` is retained as
FAIL (3011/3012; 41 skipped), not waived. Its sole failure was the new frozen-May
test searching the terminal clock only through the `cold` arm. The bounded
receipt in `terminal-test-fix/correction.json` ties the failed-source before hash
`ec9e9e42...` to the corrected after hash `90337822...`. The patch changes only
that lookup: it selects the final V3 clock, asserts `kind == phase_v3` and
ordinal 47, then reads the phase endpoint. Exact receipt mass, enthalpy,
byte-identity, and retry assertions are unchanged.

**Static cross-check:** r9's actual frozen May document has terminal
`phase_v3`, ordinal 47, mass `0.00048`, and enthalpy
`-1.465084826560739`, matching the retained assertions. The fix is appropriate
for this frozen-case regression and does not change production behavior. It
invalidates terminal source identity, so fresh strict-quality, metadata, and
full-workspace receipts are still required before final QA disposition.

## Final terminal QA disposition — 2026-12-18 UTC

**Ran evidence inspected:** `full-terminal-r2` ran locked full-workspace
nextest to exit 0: 3,012 passed, 41 skipped, in 1,261.545 s test time (1,298.475
s command wall time). Its post-run source verification reports no changed files
and unchanged HEAD/index. `quality-terminal-r2` reports PASS for format, strict
workspace Clippy (`-D warnings`), and locked doctests; `metadata-terminal-r2`
reports PASS for diff check, admission, anti-evasion, and all required
NATIVEGROUND/NATIVEPARAM/SNOWCOVER exposure and unit checks, likewise with no
source/index change.

`terminal-test-fix/r9-r2-source-equivalence.json` records 12,744 common files:
the only common-file change from r9 to r2 is the reviewed cfg(test) frozen-May
assertion correction. The r9 terminal workflow, byte, retry, compatibility, and
P2 rollback evidence is therefore attributable to the r2 production source;
the r2 full receipt closes the previously pending test-source identity.

**Static publication metadata review:** the three `.gitattributes` additions
are narrow `-whitespace` rules for this package's hash-bound `*.patch`, `*.log`,
and one retained pre-edit source artifact. They follow existing repository
custody convention and neither cover production paths nor disable text handling.
No QA defect found.

## Final findings

No blocking QA findings remain in the reviewed scope.

## Non-blocking follow-up

The publication-validator module is large (6,241 lines including tests), though
its phase and raw-ground validation are already factored into named helpers.
Monitor module cohesion in later maintenance work; it is not a release hold.

## QA pass

**PASS.** Terminal workflow, quality, authority-metadata, full-workspace, exact
test-fix custody, and publication-recovery evidence are sufficient for this
secondary QA review. This does not replace the primary numerical/science review
or the package owner's final inventory regeneration.
