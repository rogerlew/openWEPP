# QA source disposition — frozen cold-cap production cut

**Reviewer:** secondary QA/evidence reviewer  
**Scope:** disposition for the 19 files in
`native-b-cold-cap-source-r1.json`, reconciling prior component/cap/oracle QA
reviews with the frozen manifest and final supplied gate evidence. The later
Python delta-mass reference work is excluded.

## Findings

No blocking maintainability, source-custody, or test-gate defect was found in
the frozen 19-file cut.

**Static:** all 19 current files match the source manifest byte-for-byte. The
manifest binds source commit `6923553a3e4afb61e8fc845c985edb6669e29af9`,
source-diff SHA-256
`28edac5659ecacc7da71c3f0518e62bd52f29940503764e8599439bda30062fe`,
and retained release binary SHA-256
`f267b888250103edad2777d493c7d1284332b84c6e0d45e9bbd4161787230cab`.
The artifact presently has that exact binary hash and recorded size.

**Ran (supplied execution evidence, not rerun by this reviewer):**
`native-b-cold-cap-full-r1-execution.json` binds the frozen source diff to
`cargo nextest run --workspace --profile full` with exit 0; its raw log reports
2,936 passed and 40 skipped. Supplied strict-clippy, doctest, auth11, A0,
exposure, unit, and anti-evasion records report PASS. This is consistent with
the previous bounded QA findings for the sink, runfile, audit, solver,
PC5, raw-optics, radiation, and cap surfaces; no changed component requires a
fresh review wave.

**Ran (supplied evidence):** the fixed deterministic oracle comparison passes
with no failed producer predicates. The paired independently carried 10-s/3-s
reference still fails its frozen history criterion (worst clock 25 delta
`-1.6298145055770874e-9` against `1e-9`). The evidence accurately labels the
pair `FAIL` and `NOT_ASSESSED`; it is not used as a production/default success.

## Non-blocking debt and missing evidence

- `native-b-cold-cap-fmt-r1.log` contains only the Nix-shell banner. Since a
  successful `cargo fmt --check` is normally silent, it is compatible with the
  claimed pass, but it does not preserve the exact formatter command or an
  explicit exit status. Retain a command/exit capture for the frozen source
  before using this cut as final quality-gate evidence. This does not alter the
  successful full-test record or require a source change.
- Full-B cold behavior, the retained pair-history failure, numerical/oracle
  qualification, performance, dependency/security closure, and default
  activation are still HOLD. The release binary and passing full suite do not
  close those obligations.

## Bounded disposition

**PASS FOR COMMIT — frozen 19-file production/evidence cut only.** It is
acceptable to commit this exact bounded cut, with the explicit formatter-evidence
debt and all broader HOLDs preserved. Do not use this disposition to claim a
qualified cold trajectory or default adoption.

## Same-review formatter-evidence verification

**Ran (supplied execution record, inspected):**
`native-b-cold-cap-fmt-r2-execution.json` records the exact frozen-source
command `tools/dev/heavy cargo fmt --all -- --check`, source-diff SHA-256
`28edac5659ecacc7da71c3f0518e62bd52f29940503764e8599439bda30062fe`,
start `2026-12-17T09:58:14.797130+00:00`, end
`2026-12-17T09:58:17.280346+00:00`, and exit code 0. Its silent raw log is
consistent with a successful formatter check.

**Fix verification:** PASS. The earlier formatter-evidence debt is closed; all
other stated limits and HOLDs remain unchanged.
