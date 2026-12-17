# RK4 three-arm diagnostic result QA r1

Reviewer: `native_recovery_qa` (secondary QA/evidence). Scope: read-only
verification of the executed diagnostic record, not numerical-method or
trajectory qualification.

## Evidence

**Ran (author-supplied):** `native-b-rk4-three-arm-r1-execution.json` records
the ignored single test under the 600-second bound, exit 0, from
`2026-12-17T09:08:44.769259+00:00` to
`2026-12-17T09:09:14.714041+00:00` (29.9447 s). Postprocessing exit is 0.

**Static:** report SHA-256 is
`ebfeff7286e1eedb7548a1e6115856165f1e3a7e8c17fb01a6b1f8e392eb45d3`.
It pins the original input/output, history reference, solver, postprocessor,
and raw-log SHA-256 values. The report and execution record both declare
`qualification: NOT_ASSESSED`.

## Verification

- The log has exactly three named arms, each with clocks 10–15 exactly once.
  Baseline accepts supports up to 56.25 s; 1800/2048 has a 0.87890625 s cap and
  1800/4096 a 0.439453125 s cap. Actual accepted-pair counts rise accordingly
  (2048 and 4096 on clocks 11–15), so these are real cap-controlled arms, not
  relabeled copies.
- All 18 per-clock mass-reconstruction residuals are zero in the report;
  cumulative residuals are within `4.34e-19` kg m⁻².
- Maximum absolute history difference against the fine carried reference is
  `7.165363058447838e-8` for baseline and
  `5.238689482212067e-10` for each refined arm. This is an observed diagnostic
  comparison only, not a general accuracy/trajectory claim.
- Baseline custody and two reference comparisons are retained; report hashes
  match the execution manifest's raw/report identities.

## Disposition

**Bounded evidence QA PASS.** The measurement is reproducible and reported
truthfully as diagnostic-only. It does not close the original 37-history
producer comparison, qualify a numerical trajectory, or qualify B/default
adoption.
