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

## Full-r2 orchestration incident verification

**Evidence class: Static.** The retained r2 failure is genuine and must remain
FAIL. `tools/release/check_adjudicated_crap.py::production_source_manifest`
includes both `head_commit` and a hash of the complete Git index in addition to
Rust and measurement inputs. `quality_observatory.py` snapshots that manifest
before independent inventory collection and rejects any difference afterwards.
The recorded error, `source changed during independent inventory verification`,
is therefore consistent with committing/staging evidence while r2 was running,
even if the eleven Rust file hashes did not change. This is an orchestration
invalidating measurement, not a test waiver or a production-source failure.

The current frozen HEAD is `3541d8a4ff6342019777650e19bef99db835b372` and
the index was clean at inspection. A new exact-freeze full run is required;
until then, r2 does not satisfy full correctness.

## Full-r3 collection

**Evidence class: Static collection.** I inspected the r3 dispatch record and
its live log, including nextest run ID `2982dc50-147d-4c11-b0bd-976136bda1ce`.
It is correctly bound before execution to HEAD
`3541d8a4ff6342019777650e19bef99db835b372`, index
`c50c5c054d26a63371d8a55efbdf62250bc2e4df90acc0c12d3d7bc06622f962`,
and r4 source patch `8e2ee17d…`. After the bounded 45-second collection wait,
the JSON status remained `RUNNING` and no exit code, log hash, or
before/after-freeze record was available.

**Disposition:** still **HOLD pending r3 completion**. Do not replace retained
r1/r2 failures or any Clippy/V3/NG40/default HOLD with an inferred pass.

### Same-review completion update

The r3 record subsequently completed and supersedes only the pending status
above: exit 0, nextest run ID `2982dc50-147d-4c11-b0bd-976136bda1ce`, **2977
passed / 40 skipped**, elapsed 885.233 s, raw log SHA-256
`b2bf5da99eb621c8af9f6775fa261f55b647540e539f2152432c8e0ec8f0a532`.
Its recorded repository-before and repository-after HEAD/index are both exactly
the frozen `3541d8a4ff6342019777650e19bef99db835b372` and
`c50c5c054d26a63371d8a55efbdf62250bc2e4df90acc0c12d3d7bc06622f962`.

**PASS — exact-freeze full correctness evidence for r4.** This closes the full
test failure/invalidated-measurement gate only. Strict Clippy, the V3 final
guard, incomplete NG40/reference matrix, security and default qualification
remain HOLD.
