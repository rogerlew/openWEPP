# Secondary QA — frozen Rust evidence r4

**Evidence class: Static.** I inspected r4 freeze manifest/source hashes,
focused cap-fixture log, full r1/r2 status, terminal-check manifest and logs,
and dark/daylight workflow execution records. I did not run Cargo while r2 was
active.

## Findings

1. **HIGH — strict Clippy remains failing on the phase cut.**
   `phase-terminal-clippy-r1.log` exits 101 with 27 diagnostics, including
   phase-solver large enum variants, duplicated match arms, excessive function
   length/arguments and large by-value `Ledger` parameters. This is a required
   `-D warnings` gate failure, not cosmetic noise; the r4 manifest correctly
   retains it as a HOLD.

2. **HIGH — full correctness has not yet passed at the r4 hash.** The r1 full
   run is an honest failure (2976 pass, one cap fixture failure) for r3 patch
   `52a4…`. The focused r4 fixture repair passes, but r2 is still `RUNNING` for
   r4 patch `8e2ee17d…`; it cannot yet replace the failed full result.

3. **MEDIUM — byte-preservation workflows bind the r3 production binary, not
   the r4 test cut.** Dark and daylight runs are well-custodied and both match
   their old output SHA exactly using binary `57671b06…`, but their execution
   records name r3 patch `52a4…`. The r4 manifest states the sole delta is a
   test fixture restoration, so this is consistent static evidence of unchanged
   production behavior, not an exact-r4 workflow result. Retain that distinction
   until r2 and terminal evidence are reconciled to r4.

## Verified evidence

- `phase-cap-fixture-fix-r1.log` shows the repaired focused test passing.
- r1 terminal fmt, doctests and auth11 pass, and the release binary identity is
  recorded. The two compatibility workflows have input, binary and exact output
  hashes, and both exit 0.

## Bounded verdict

**HOLD — no regression bypass demonstrated, but r4 is not gate-clean.** Retain
the V3 final guard, incomplete NG40/V3/reference matrix, nonzero-day fixture,
security/default, Clippy, and exact-r4 full-correctness HOLDs. No phase
publication or qualification follows from the compatibility workflows.
