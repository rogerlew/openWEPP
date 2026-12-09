# QA/evidence review — practical seasonal stability

Reviewer: `/root/regime_qa`, independent QA/evidence reviewer. Scope is the
new package-local seasonal collection/analysis evidence workflow, exact reuse
provenance, and claim/gate quality. The committed Rust diagnostic and physical
design are reused and not re-reviewed as new production authority.

Evidence class: **Static.** Reviewed `package.md`, `protocol.json`, the accepted
correctness review, the present `run_study.py`, and selected retained prior raw
records/build custody. No runner, simulation, or subprocess was launched.

## Findings

### HIGH — arbitrary return-code-one stderr can be mislabeled a typed numerical failure

`artifacts/run_study.py:58-61` labels any process with `returncode == 1`, fewer
than 90 rows, and nonempty stderr as `TYPED_FAILURE`. It does not require the
previously frozen exact minimum-step/consecutive-rejection error grammar, nor
reject a CLI, domain, nonfinite, closure, malformed-output, or unrelated process
failure that happens to use exit code one. This regresses the predecessor
collector's fail-closed taxonomy and conflicts with the package requirement to
preserve typed guards.

Before result-bearing execution, accept only the declared exact numerical error
forms with coherent failed-day/support identity; all other nonzero outcomes must
halt with raw evidence preserved. Add optimized-Python negative tests showing
that each forbidden failure class cannot enter the matrix as a typed scientific
failure.

### HIGH — reused rows lack the required immutable identity binding

`artifacts/run_study.py:63-70` reads the six prior rows and validates their
configuration and binary argv string, but it does not bind predeclared SHA-256
identities for each prior JSON/stdout/stderr stream or verify the source/binary,
forcing/initial-state, observation mode, and numerical-constant identities
required by the accepted correctness review. The prior raw `cell-120.json`, for
example, contains no source/binary/protocol hashes itself. As written, a changed
or internally self-consistent wrong retained stream could be reused, and current
binary existence does not establish that it is the historical executable.

Before measurement, freeze a six-row manifest with the expected raw hashes and
their prior custody/build/protocol identity chain. The collector must verify that
manifest before parsing/reusing any row; mismatch or absence must halt, never
substitute/rerun the reused cell. Preserve old clocks only as provenance and keep
them out of fresh timing statistics.

### MEDIUM — the accepted phase and endpoint obligations have no implemented analysis gate yet

The current package contains no analyzer or focused test evidence implementing
the correctness review's required six-pair inner-square `U`, aligned daily and
prefix phase operands, independent sampled cover-classification status, boundary
semantics, or numeric/event disposition. `protocol.json` records the high-level
screen, but does not freeze these executable operands and statuses.

Before freezing the study, add and test an import-safe analysis path that:

- computes daily and prefix phase discrepancies on aligned 90-day sequences for
  every separate signed and gross ledger;
- evaluates all six unordered square pairs per metric with exact `<=` boundaries;
- makes inner endpoint-sequence mismatch `UNRESOLVED`, emits candidate `MATCH` or
  `DISAGREE` separately, and never lets numeric pass erase disagreement; and
- retains truncated subdaily-event comparison as separately unresolved.

## Non-blocking follow-ups

- The frozen 11-cell matrix, six exact cell identities (120/122/124/126/130/131),
  practical budgets, and no-cross-epoch-cost rule are coherent with the package
  and accepted correctness review. Keep this distinction explicit in final
  result prose.
- At the final review, reconcile the exact five fresh launches, result custody,
  raw 90-day alignment, operand reconstruction, and any statement about coupled
  production readiness; this package may not convert a seasonal numerical screen
  into production cost or default qualification.

## Preflight disposition

**HOLD FOR TOOLING FIX VERIFICATION.** The adopted square and `E + U` design is
usable for its bounded exploratory purpose, but its required fail-closed failure
taxonomy, immutable six-row reuse provenance, and concrete phase/endpoint
analysis gates are not yet present. No result-bearing simulation should start
until these findings are implemented, tested under Python `-O`, frozen, and
independently rechecked.

## Same-reviewer frozen-tooling verification

Evidence class: **Static + supplied optimized-Python tooling record.** Inspected
the finalized collector, analyzer, protocol, focused tooling checks, and all
29 frozen custody entries. Direct SHA-256 recomputation found zero custody
mismatches. No collector, diagnostic, or simulation was invoked.

### Findings

No remaining premeasurement QA blocker found.

- **PASS — typed failure and record guards.** The collector now accepts a
  nonzero cell only with return code one, the exact retained metadata line, an
  exact minimum-step/consecutive-rejection grammar, coherent failed-day identity,
  and finite local support. The parsing layer also checks terminal/final-state/
  ledger/header/controller/checksum/event-kind identities. Twelve terminal
  poison cases and the retained real minimum-step failure are covered under
  Python `-O`.
- **PASS — immutable reuse provenance.** Each of the six prescribed raw
  JSON/stdout/stderr triplets is separately custody-bound. The collector checks
  frozen custody before and during the matrix, then verifies exact prior
  configuration/argv, 90-day chronology schema, and successful status. Custody
  binds the unchanged source (`5392bc1b…e7a3`), observed binary
  (`3d42d879…d459`), prior protocol/build identity, declared embedded forcing,
  and initial-state provenance. Reused clocks remain explicitly excluded from a
  fresh timing population.
- **PASS — executable seasonal screen.** The analyzer computes all six
  unordered inner-square pairs per separate state/daily-phase/prefix-phase
  metric, keeps sampled endpoint classification separate, and emits unresolved
  status rather than overriding endpoint disagreement with a numeric result.
  Cover threshold `0.01` is frozen in protocol and used by the analyzer. Trend
  levels now run coarse-to-fine (caps 900/225/60; multipliers 1e5/1e4/1e3).
- **PASS — required boundary coverage.** Supplied `-O` checks construct
  nextafter-below, exact-equality, and nextafter-above cases for both the
  reference-spread `U <= 0.2B` and candidate `E + U <= B` predicates. They
  confirm inclusive equality and the correct unresolved/fail outcomes above the
  respective boundary.

## Non-blocking follow-ups

- Final review must reconcile exactly five fresh launches with the six immutable
  reuses, raw 90-day alignment, independent arithmetic, final custody, and
  package claims. A seasonal numerical result remains neither a production cost
  measurement nor a default/coupled-path qualification.

## Premeasurement disposition

**PREFREEZE QA CLEARANCE — APPROVED FOR THE DECLARED FIVE NEW SIMULATIONS.**
The prior HIGH and MEDIUM findings are resolved in the frozen 29-input cut.
This clearance is restricted to the predeclared 11-cell seasonal sensitivity
study, with parent-only execution. It does not approve reruns, matrix changes,
production activation, or a production runtime claim.

## Terminal raw evidence, arithmetic, and claim review

Evidence class: **Ran (retained parent-executed raw records) + Static.** No
collector, diagnostic, or simulation was launched by this reviewer. Inspected
the complete index, five fresh raw records and streams, six reuse bindings,
analysis, study log, package narrative, and frozen custody.

### Findings

No terminal QA blocker found.

- **PASS — complete fixed matrix and reuse separation.** The index has exactly
  11 complete 90-day chronology rows (990 daily endpoints): five fresh cells and
  the six predeclared immutable reuses. All five fresh streams have exit zero and
  empty stderr; all daily event-accounting identities hold. Recomputed hashes
  confirm every six-reuse prior JSON binding and all 29 frozen custody inputs.
  Fresh process clocks appear only on the five fresh records; reused rows retain
  their old timing under `old_timing` and are not included in a new timing
  population.
- **PASS — independent seasonal arithmetic.** Independently reconstructed all
  16 reference-spread U metrics from the four inner-square daily records,
  including each zero-origin phase prefix across all six unordered pairs. Every
  value matches `analysis.json`; all 11 combined status values are `PASS` and
  the inner sampled endpoint square is `MATCH`. Recomputed m1e6/c900 and
  m1e6/c3600 maxima agree with the narrative, including the reported store,
  temperature, cover, cumulative-phase, water-percent, raw-Wmax, and
  shared-depletion values.
- **PASS — event and endpoint limits are preserved.** Raw accounting gives
  111,276 creation/exhaustion boundaries, 4,214 retained event records,
  107,062 omitted records, and 65 truncated daily records. Maximum daily
  endpoint cover is 0.00022383495, below the frozen 0.01 threshold. The package
  correctly calls endpoint classifications sampled agreement only and keeps all
  subdaily event comparisons unresolved; it does not infer snow duration,
  crossings, or exact event timing.
- **PASS — claim discipline.** The final narrative accurately frames the result
  as fixed-synthetic-chronology practical sensitivity, not physical truth,
  observational/legacy validation, production cost, or default activation.
  It correctly retains earlier three-replicate component costs as contextual
  prior evidence rather than pooling/ranking them with the five new chronology
  clocks. Its recommended coupled-consumer/canonical-admission next step stays
  outside this analysis-only package.

## Non-blocking follow-up

- A successor that seeks seasonal qualification needs meaningful threshold-
  crossing/event and forcing coverage, plus authentic coupled native-ET/OFE/run
  measurements. The present all-below-threshold endpoints and truncated events
  cannot establish those properties.

## Terminal QA disposition

**QA PASS — bounded seasonal synthetic sensitivity study complete.** The five
fresh executions, six immutable reuses, arithmetic, custody, and narrative are
internally consistent. The accepted conclusion is limited to the predeclared
numeric screen under this chronology; no production/default or full-event
qualification is authorized.
