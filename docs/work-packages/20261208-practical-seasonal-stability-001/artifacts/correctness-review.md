# Independent correctness review

## Premeasurement scientific-design review

Evidence class: **Static**. Reviewed the adopted design in `package.md` against
the retained prior diagnostic schema and prior 90-day cell matrix. No simulation
was executed by this reviewer. The Rust diagnostic, physics, and prior source
review are unchanged and are not reopened here.

### Findings

#### HIGH — freeze aligned phase-metric operands before measurement

`package.md` requires phase metrics for both "maximum daily increments" and
"maximum cumulative prefix differences," but the first phrase is not by itself
an executable comparison definition. The frozen analyzer must define, for each
signed phase ledger and each gross melt/refreeze ledger, the daily metric as
`max_day(abs(delta_a[day] - delta_b[day]))` and the prefix metric as
`max_day(abs(prefix_a[day] - prefix_b[day]))`, with prefixes starting at zero and
including the current day. It must not compare the two trajectories' independent
maxima, sum absolute increments into a new physical ledger, or combine distinct
phase fields. Cycle-end days and final-day signed differences are reporting
coordinates of those same prefixes, not additional acceptance budgets. Units are
kg m^-2 in raw rows and mm after the declared water conversion. This must be
frozen in protocol and guarded before any result-bearing launch.

#### MEDIUM — endpoint-classification disposition must remain separate and fail closed

The daily `cover >= 0.01` predicate is well defined, but a candidate disagreement
is currently described only as something to report. Freeze an explicit sampled
classification status: the four inner-square Boolean sequences must be identical
or classification resolution is `UNRESOLVED`; when resolved, each candidate is
`MATCH` or `DISAGREE` against that common sequence. A numeric budget `PASS` must
not erase `DISAGREE`, and no combined seasonal-stability `PASS` may be reported
unless its classification status is also `MATCH`. This sampled endpoint status
must remain distinct from subdaily creation/exhaustion event topology, which is
`UNRESOLVED` whenever retained event evidence is truncated.

#### MEDIUM — exact six-row reuse identity is a premeasurement gate

The six exact prior chronology records are configurations `m10000-c60`,
`m10000-c900`, `m100000-c60`, `m100000-c900`, `m1000000-c900`, and
`m1000000-c3600` (prior cells 120, 122, 124, 126, 130, and 131). The frozen
collector must enumerate these records, verify their raw stream/JSON hashes and
successful 90-day identity, and prove equality of the diagnostic binary, source,
initial state, forcing chronology, observation mode, numerical constants, and
configuration argv. It must preserve their original clocks/provenance and must
not launch them again. A missing or mismatched reusable record is an integrity
failure, not authority to substitute or rerun it.

### Design assessment and required tooling guards

The core numerical screen is sound for this bounded A6 study. For every field and
metric, `U` is the maximum of the six pairwise discrepancies among the four inner
trajectories. Requiring `U <= 0.2 B` establishes the declared observed-resolution
margin; requiring `E + U <= B`, with `E` measured against the designated
`(1e3,60s)` trajectory, conservatively charges candidate discrepancy and observed
reference spread to the same budget. This is not an estimator of truth or an
asymptotic error bound, and the package correctly forbids that interpretation.

Before measurement, the protocol/analyzer must additionally guard the following
without changing the adopted design:

- exactly 11 unique configurations, exactly six immutable reuses and five new
  launches, with no retries or substitutions;
- all trajectories aligned on exactly 90 carried daily endpoints and the same
  day indices before any pairwise arithmetic;
- `U` computed from all six unordered inner-square pairs separately for each
  state, daily-phase, and prefix-phase metric; any missing/nonfinite operand makes
  that metric `UNRESOLVED`;
- three stores, two temperatures, cover, three signed phase ledgers, and both
  gross ledgers screened separately against their declared budgets;
- raw `Wmax` and the inherited shared-depletion consequence computed and reported
  separately, without treating `Wmax` as water storage or silently applying a
  budget. The inherited consequence uses
  `r*=min(Sa/Wa,Sb/Wb)` when both snow stores are positive and compares
  `Wa*r*` with `Wb*r*`; if either snow store is exactly zero, the shared remaining
  range is the declared zero pair;
- exact boundary semantics `<=` for `U <= 0.2B` and `E+U <= B`, tested at, just
  below, and just above both boundaries under optimized Python; and
- raw closure/source/phase reconstruction from operands, with typed failures,
  malformed rows, wrong carry/reset, wrong duration, duplicate/missing days, and
  hash mismatches rejected before analysis.

Reused and newly executed cells may support one scientific comparison matrix,
but their clocks belong to different scheduling epochs. The package correctly
forbids constructing a new timing population from them; the analysis must not
rank or claim cost differences across this 11-cell mixed-provenance set.

### Residual risk before tooling

The synthetic 90-day forcing, fixed daily sampling, practical owner-selected
budgets, and one inner square cannot establish field accuracy, legacy agreement,
continuum convergence, unique event crossings, or coupled production readiness.
Those are explicit scope limits, not defects. No new simulation may start until
the three findings above are concretely resolved in the frozen scripts/protocol
and independently rechecked.

### Premeasurement verdict

**HOLD FOR FROZEN TOOLING AND FINDING VERIFICATION.** The adopted reference-square
and `E+U` scientific design is acceptable. Measurement remains blocked only on
the precise phase operand, endpoint-classification disposition, and exact reuse
identity/guard implementation described above; no Rust or physics change is
requested.

## Draft-tooling preflight

Evidence class: **Static**. Reviewed the evolving draft protocol, runner,
analyzer, and focused checks. No simulation was executed. Parent independently
identified and assigned fixes for the wrong shared-history operand, missing
cycle-end prefixes, insufficient-reference status precedence, storage-budget key
lookup, erased `assert` checks under optimized Python, missing custody enforcement,
and incomplete grid labels. The following additional blockers were returned on
the inspected draft.

### Additional findings

#### HIGH — analysis entry point references locals that do not exist

After extracting `analyze(rows)`, `analyze_study.py::main` writes its returned
object and then attempts to print `square_cover` and `candidates`, which are local
only to `analyze`. A real analysis invocation therefore raises `NameError` after
writing an output file. The entry point must derive its summary from `out` and a
focused check must call the actual main-path logic, not only the helper.

#### HIGH — parsed terminal state, ledgers, and header aggregates are not validated

`run_study.py::parse` reads exact terminal `state` and `ledgers` records but
discards them. `validate` does not require finite/domain-valid terminal operands,
equality with the final daily state and cumulative ledgers, or consistency of the
full header's controller, phase, gross-transfer, event, omission, truncation, and
checksum aggregates with daily rows. Retained events are checked only by total
count rather than creation/exhaustion kind separately. A malformed or drifted
observation record can therefore be admitted as a complete scientific row.

The unchanged fixed-schema diagnostic permits exact fail-closed validation here.
Collector consistency checks must bind final state and cumulative ledgers to the
daily output, separately count retained event kinds, and reconcile all relevant
header totals. Independent physical operand reconstruction remains separately
required at terminal review.

#### MEDIUM — known candidate endpoint disagreement is mislabeled unresolved

The analyzer maps every endpoint status other than `MATCH` to combined
`UNRESOLVED`. Only incomplete/failed input or disagreement within the inner
reference square is unresolved. Once the square establishes a common Boolean
sequence, a different candidate sequence is a known `DISAGREE`; it must remain
visible as such and must yield combined `FAIL` or an explicit combined
`DISAGREE`, never an unresolved status that obscures the observed mismatch.

#### MEDIUM — endpoint threshold is duplicated and its boundary is untested

The adopted `0.01` threshold remains prose plus a hard-coded analyzer literal.
Freeze it as one numeric protocol field used by analyzer and tests. Verify
`cover == threshold` is covered and the immediately adjacent representable values
fall on their respective sides.

#### MEDIUM — reversal/plateau reporting remains unimplemented

The grid helper receives `ref` but does not use it. Its labels only distinguish
an exactly-zero pairwise edge (`PLATEAU`) from any nonzero edge (`CHANGE`) and
explicitly decline to infer reversals. This does not implement the adopted request
to report observed outer-grid reversals and plateaus. Freeze an operand-level
definition (for example adjacent changes in each metric's discrepancy to R),
report the exact values supporting each label, and avoid fitted-order or continuum
claims.

#### MEDIUM — synthetic end-to-end poisons alter the reference square

The draft `E+U` failure check changes `m10000-c225`, an inner-square member, by
`0.05 mm`. That makes `U > 0.2B`, so the correct result is `UNRESOLVED`, not the
expected candidate `FAIL`. The endpoint poison likewise changes an inner member,
testing reference-resolution failure rather than candidate disagreement against a
resolved square. Use a separate inner perturbation at or below `0.2B`, then poison
an outer candidate to test `E+U` failure and known endpoint disagreement. Include
at/below/above boundary cases under optimized Python.

### Draft-tooling verdict

**HOLD; DO NOT MEASURE.** The additional entry-point, terminal-record, status,
threshold, grid-label, and synthetic-fixture defects require correction alongside
the parent's already assigned findings. Same-reviewer verification is required on
the final concrete cut and frozen custody.

## Same-reviewer premeasurement verification

Evidence class: **Static + Ran no-subprocess guards**. Reviewed the final frozen
protocol and tooling at SHA-256 identities:

- `protocol.json`: `d894c8d781ed0d61e1b358c15ef82a05c1990d6baa51e4bf53e9ac6a069bd7cc`;
- `run_study.py`: `0a683ef5b5cbf614135324df96ea116aadedfe196406f4af4cc5383dab0ca624`;
- `analyze_study.py`: `e2b224ec8bcbad253792290d2ea921d5c2b626a7773f9d96762da76aded5246e`;
- `check_tooling.py`: `752bf5fd4e6d784f9e8c24e0a256095375477adbf84bd3769a7d76c554479362`;
- `custody.json`: `c8dbad140a437a732aaee6ca157b2812df1d2884a5f7082606ba1b34900d36f5`.

No result directory existed, and this reviewer launched no diagnostic simulation.

### Finding verification

- **Phase operands resolved.** Daily phase discrepancy is aligned day-by-day;
  prefix discrepancy accumulates each ledger independently from zero. Signed
  cycle-end reports cover days 30, 60, and 90. Storage, temperatures, cover, three
  signed ledgers, and both gross ledgers retain separate metrics and budgets.
- **Reference status and boundaries resolved.** `U > 0.2B` is `UNRESOLVED`, not
  candidate failure. With resolved `U`, `E+U > B` is `FAIL`; equality passes.
  Optimized synthetic checks exercise immediately below, exactly at, and
  immediately above both predicates.
- **Endpoint status resolved.** One machine-readable
  `covered_endpoint_threshold=0.01` feeds the analyzer. Equality is covered;
  below/equal/above boundary checks pass. Inner-square disagreement is
  `UNRESOLVED`; a known outer-candidate disagreement produces combined `FAIL`
  while preserving its separate numeric status.
- **History and event reporting resolved.** Shared-depletion consequence uses
  endpoint snow and `Wmax`, not source mass. Raw `Wmax` remains separately
  observational. Truncated subdaily events remain explicitly unresolved and do
  not become endpoint acceptance.
- **Terminal record integrity resolved.** The collector exact-parses the fixed
  schema and binds final state/cover/volume, external/source/surface/snow/soil
  ledgers, daily duration, controller totals, rolling checksum, phase/gross/event/
  omission/truncation aggregates, and retained creation/exhaustion kinds. Twelve
  independent terminal poisons are rejected; the retained real minimum-step form
  remains accepted as the only relevant typed numerical taxonomy alongside the
  declared 64-rejection form.
- **Analyzer and trend reporting resolved.** The real analysis entry point is
  exercised without `NameError`. Grid trend operands are discrepancy to R at
  coarse-to-mid-to-fine levels (`900,225,60 s` and
  `100000,10000,1000`), with exact plateau/reversal labels and no fitted order or
  continuum claim.
- **Optimized guards resolved.** Required checks use explicit exceptions rather
  than removable `assert` statements. The synthetic outer candidate, rather than
  an inner-square member, supplies candidate budget and endpoint disagreement
  poisons. The no-subprocess suite passes under `.venv/bin/python -O`.
- **Reuse and custody resolved.** The exact six prior cells 120, 122, 124, 126,
  130, and 131 validate as complete 90-day rows with their original argv and raw
  streams. Independent verification confirms all 29 unique custody paths and
  hashes, including protocol/scripts, prior source and observed binary, build/
  protocol/host/test evidence, and all 18 reused raw files. Missing or changed
  custody fails closed in both collection and analysis. Reused clocks remain
  provenance only; no mixed-epoch timing population or scalar regime weight is
  constructed.

### Ran evidence

`.venv/bin/python -O artifacts/check_tooling.py` completed successfully and
reported: six immutable reuse validations; malformed stdout, failure taxonomy,
cell identity, aligned phase, endpoint and missing-row checks; protocol endpoint
boundary and coarse-to-fine convention; exact reference-spread and candidate-
budget boundaries; 12 terminal-record poisons; and acceptance of the retained
real minimum-step record. The suite imports tooling without invoking the runner's
`main` and prints that no subprocess was launched. A separate independent hash
walk verified 29 unique custody entries.

### Residual risk before results

This clearance establishes input identity and executable comparison semantics,
not a scientific result. Any failed/missing new cell remains retained and makes
dependent metrics unresolved. Synthetic forcing, daily endpoint sampling,
truncated subdaily events, practical owner-selected budgets, and the single inner
square retain the limitations recorded above. Terminal review must independently
reparse the five new and six reused raw trajectories, reconstruct conservation/
source/phase operands, and recompute all pairwise `U`, candidate `E`, statuses,
classification sequences, cycle endpoints, and grid labels.

### Premeasurement verdict

**APPROVED FOR THE EXACT FROZEN FIVE-NEW-CELL COLLECTION.** All premeasurement
correctness findings are resolved on the custody-bound cut. This clearance permits
only the parent-owned launch described by the package; it does not authorize a
reviewer simulation, retry/substitution, production/default activation, seasonal
accuracy claim, event-time acceptance, or mixed-epoch timing comparison.

## Terminal correctness review

Evidence class: **Static + Ran independent retained-evidence reconstruction; no
simulation or repeat**. Reviewed the five new raw trajectories, six immutable
reused trajectories, final result index, analysis, run logs, package claims, and
unchanged 29-input custody. `independent_final_reconstruction.py` imports neither
the collector nor analyzer.

### Findings

No blocking numerical, conservation, source-accounting, comparison, classification,
serialization, reuse, or scientific-claim finding remains. Every accepted
premeasurement correction remains present in the measured cut, and no result-
driven predicate, budget, reference, threshold, or forcing change occurred.

### Raw identity and physical reconstruction

The independent parser verifies all 11 ordered protocol cells, five fresh JSON/
stdout/stderr triplets, six prior raw triplets and their retained hashes, exact
argv for every fresh cell, empty successful stderr, complete 90-day support, and
raw-to-index equality. All 29 frozen input hashes still match. The five fresh
cells each ran once; all 11 cells are `COMPLETE`, yielding 990 carried daily rows.

Across those 990 rows, independently reconstructed maximum absolute residuals are:

- total mass: `1.0524e-11 kg m^-2`;
- daily source mass: `1.5346e-14 kg m^-2`;
- daily source heat: `6.3733e-11 J m^-2`;
- prescribed warm/cold heat: `2.0917e-7 J m^-2`;
- joint-plus-soil energy: `9.3965e-6 J m^-2`;
- soil ledger: `1.5538e-6 J m^-2`;
- source-separated phase: `1.3498e-13 kg m^-2`; and
- gross-liquid reconstruction: `1.2213e-15 kg m^-2`.

Terminal source mass differs from analytic `0.07776 kg m^-2` by at most
`9.437e-15 kg m^-2`; terminal source heat differs from analytic
`-818.8128 J m^-2` by at most `2.806e-9 J m^-2`. Rolling checksums, terminal
state/ledgers, daily support, and event accounting also reconstruct from raw
operands.

### Independent comparison arithmetic

The reconstruction independently evaluates all six inner-square pairs for every
state, aligned daily-phase, and cumulative-prefix metric; candidate discrepancy
to R; cycle-end days 30/60/90; raw history and shared-depletion consequence;
water percentages; endpoint sequences; all 12 grid edges; and all 96 trend labels.
The resulting nested analysis matches `analysis.json` field-for-field within
floating arithmetic tolerance.

All reference spreads satisfy `U <= 0.2B`, and all 11 candidates satisfy every
`E+U <= B` screen. Inner-square endpoint status is `MATCH`; every candidate is
numeric `PASS`, endpoint `MATCH`, and combined `PASS`. Selected narrative values
independently match:

- `m1000000-c900`: maximum store `0.0006570814 mm`, temperature
  `0.0012177909 K`, cover `3.93013e-7`, cumulative phase `0.0006570814 mm`,
  water difference `0.0772786%`;
- `m1000000-c3600`: maximum store `0.0027794909 mm`, temperature
  `0.0051513232 K`, cover `1.31990e-6`, cumulative phase `0.0027794909 mm`,
  water difference `0.328413%`.

The maximum `(E+U)/B` over all metrics is `0.01457` for the 900-second practical
setting and `0.05391` for the 3600-second setting, both limited by soil
temperature. Trend counts are exactly 78 nonincreasing-on-refinement, 17
reversals, and one nondecreasing observation. These are exact three-level
descriptions, not a monotonic-convergence or order claim.

Raw `Wmax` and shared-history consequence are correctly separate: the reported
large raw differences do not become water-store errors. The 900/3600 shared-
depletion discrepancies (`3.669e-6` and `1.3118e-5 kg m^-2`) match the independent
formula. Cycle-end state and phase-prefix values match analysis; no state field is
summed and mislabeled as cumulative drift.

### Endpoint and event limitation

All 990 sampled endpoints are below the frozen `cover >= 0.01` threshold; maximum
endpoint cover is only `0.00022383495`. Therefore sequence `MATCH` has no observed
threshold-crossing coverage. It cannot establish continuous covered duration,
deep/persistent snow behavior, or crossing uniqueness.

Raw observations contain 55,638 creation and 55,638 exhaustion boundaries
(111,276 total), 4,214 retained records, 107,062 omitted records, and 65 truncated
daily rows. Every candidate/reference subdaily event comparison is correctly
`UNRESOLVED_TRUNCATED`. Numerical and sampled-endpoint passes do not override
that limitation.

### Residual risk and missing qualification

This is bounded A6 sensitivity evidence under one synthetic 90-day chronology and
owner-selected practical budgets. `U` is observed inner-square spread, not a
truth-error bound. The study provides no empirical/legacy accuracy, meaningful
threshold-crossing or persistent/deep-snow coverage, untruncated event-time
acceptance, or continuum convergence. New chronology clocks and reused clocks are
not pooled or ranked; prior component timings still exclude native ET, coupled
receivers, authentic hillslope/run work, scaling, and RSS. Production authority,
default admission, and retained cost targets therefore remain open exactly as the
package states.

### Terminal verdict

**APPROVED FOR BOUNDED SYNTHETIC SEASONAL-SENSITIVITY CLOSURE.** The measured
physical evidence, all comparison/classification arithmetic, and package
interpretation are correct within the adopted scope. This approval does not
authorize production/default activation, a canonical numerical change, event-time
acceptance, full seasonal scientific accuracy, or production cost qualification.
