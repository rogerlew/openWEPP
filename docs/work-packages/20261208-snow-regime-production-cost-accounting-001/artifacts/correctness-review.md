# Independent correctness review — snow-regime production cost accounting

Reviewer: `/root/regime_correctness`, independent correctness/authority review.
Scope: package-local regime fixtures, observation non-interference, attempted
versus accepted accounting, endpoint reconstruction, and timing/accounting guard
workflow. The unchanged carrier science is reused from the accepted review of
`20261208-fractional-snow-thin-snow-coupled-feasibility-001`; it was not
re-adjudicated. Evidence class: **Static + Ran**. Source reviewed at SHA-256
`75f9768b4df5f1fefa785034d84905befacf850dae006656cdf7019662205664`.

## Findings

### HIGH — fixed before freeze: persistent fixture violated its cover/history state

The first regime cut set persistent `f=0.25` while retaining `S=0.25 kg m^-2`
and `Wmax=1 kg m^-2`. The selected relation requires `f=cover(S/Wmax)`, which is
approximately `0.99969927134`, so the initial fixture did not match its declared
scenario or the previously reviewed state representation.

Fix verified in
`probes/thin_snow_regime_cost_diagnostic.rs` (`base`) and
`artifacts/scenario-matrix.json`: persistent and transition now both retain the
history-consistent base state; only their later forcing differs. The invalid
functional logs are preserved under `artifacts/failed-fixture-attempt/`. The
corrected persistent output has positive snow for all sampled accepted source/
heat states (`min=0.25`, `max=0.250648000000143534 kg m^-2`), exactly 86,400
accepted snow-supported seconds, zero thresholded phase suboperations, and a
cold `266.514137214903542 K` endpoint.

### HIGH — fixed before freeze: result guards were disabled by optimized Python

The first `artifacts/run_timing.py` and `artifacts/account_costs.py` drafts used
Python `assert` for result-bearing row, reset, duration, on/off equivalence,
sample-count, and mixture-weight checks. `python -O` or `PYTHONOPTIMIZE` would
remove them and permit invalid evidence to reach the summaries.

Fix verified: both scripts now use explicit fail-closed `RuntimeError` checks.
AST inspection found zero `Assert` nodes and both scripts compile at Python
optimization level 2. The retained optimized-mode poison run accepted all six
valid functional records and rejected all 18 missing-day, wrong-reset, and
wrong-duration mutations (`artifacts/buildlogs/runner-optimized-guards.log`).

No unresolved correctness finding blocks measurement freeze.

## Independent reconstruction and non-interference

Reviewer-owned `artifacts/independent_reconstruction.py` independently computes
mass and caloric enthalpy from emitted endpoint state, snowfall receipt mass and
`ci=2106 J kg^-1 K^-1` source heat from physical forcing time, and soil transfer
from `180000 J m^-2 K^-1` times endpoint temperature change. It does not import
the Rust probe or reuse its closure functions. The byte-retained result is
`artifacts/independent_reconstruction.json`; all checks pass.

- Maximum absolute endpoint mass residual is
  `5.980e-13 kg m^-2`; maximum source-mass residual is
  `3.340e-16 kg m^-2`; maximum source-heat residual is
  `7.798e-12 J m^-2`.
- Maximum joint snow/litter enthalpy residual is
  `3.625e-7 J m^-2`. Maximum independently reconstructed soil-transfer and
  total-system residuals are `1.551e-6` and `1.913e-6 J m^-2`, respectively,
  within the retained absolute-plus-relative energy criterion.
- For every regime, observations-off and observations-on match exactly in final
  physical state, all material/heat ledgers, original carrier/accepted/rejected
  counts, and checksum. Observation fields are absent from `agree` and cannot
  change controller acceptance.
- Attempted counters accumulate all full and two-half candidates, including
  rejected trials. Accepted occupancy/cover/phase observations commit only the
  selected two-half path after `agree`. Each case satisfies
  `carrier = 3*(accepted+rejected)` and accepted free plus snow-supported time is
  exactly 86,400 seconds.
- Accepted source mass is `0` for snow-free and `0.000648 kg m^-2` for both snow
  cases, exactly the physical-time rate integral rather than attempted-call
  accumulation. This independently confirms rejected source candidates do not
  consume the physical ledger.
- Snow-free has zero attempted source calls, zero attempted snow-flux evaluations,
  zero snow-surface heat, zero cover support, and 86,400 genuine snow-free
  seconds while the non-snow soil transfer remains active.
- Persistent snow has 86,400 snow-supported seconds, positive snow throughout,
  and zero phase suboperations above `MA=1e-9 kg m^-2`.
- Transition retains the frozen `(carrier, accepted, rejected)` tuple
  `(391650, 65512, 65038)` and checksum `6521398806942098498`. Its 73,328
  accepted-path phase suboperations above `MA` establish actual phase activity;
  this is not inferred from the fixture name.

Area and time normalization are coherent for the declared tile basis: source
rates in `kg m^-2 s^-1` integrate over accepted seconds to `kg m^-2`, heat flux
in `W m^-2` integrates to `J m^-2`, and fractional cover integrates to
`m2 s per m2 tile`. No OFE area multiplier or attempted-trial duration enters
the physical ledgers.

Ran independently on the final source: warnings-denied Rust test builds passed
10/10 with observations off and 11/11 with observations on. Ran the independent
reconstruction over all six corrected functional logs. Inspected the frozen
custody, build identity, exact pinned flags, final functional outputs, and the
retained package test/format/Clippy logs.

Independent script SHA-256:
`84f67d7096a5793c7825e168fe11cff08b649f4cc8b862f8b3803445cf8e5b4b`.
Result SHA-256:
`4187a8b47953c6c53d302f65b36e2cc7baa3cde60ee22354b7bf74a74017a8cb`.

## Residual risk and missing tests

- This is a premeasurement review. The 30-process timing campaign, all 960
  per-day rows, median/paired-overhead arithmetic, conditional mixtures, edge
  fractions, and century projections have not yet been reviewed. The same
  reviewer must inspect those retained results before final disposition.
- `phase_events` counts numerical carrier suboperations whose phase-mass change
  exceeds `1e-9 kg m^-2`; it is neither a unique nor exhaustive physical event
  census. Accepted snow occupancy samples committed fine-path source/heat states,
  not continuous-time roots between endpoints.
- Every measured day resets to a synthetic initial state. No representative
  native workload weights exist, so the six declared mixtures remain explicit
  assumptions. They cannot qualify chronological production runtime, scaling,
  RSS, complete optics/canopy physics, or the full coupled model.
- The probe intentionally duplicates the prior package-local experimental
  carrier so the previous result remains immutable and the new frozen experiment
  is self-contained. This is acceptable only in diagnostic custody; no duplicate
  production algorithm or independent science authority is created. The frozen
  transition checksum/count control must remain the drift guard.

## Prefreeze verdict

**APPROVED FOR THE DECLARED RESULT-BEARING TIMING CAMPAIGN.** The corrected
fixtures and observations preserve the prior physical trajectory and controller,
attempted and accepted accounting have the required rollback/time semantics, and
the runner now fails closed. This approval is limited to the isolated diagnostic;
production practicality and final accounting remain pending actual timed evidence.

## Final timed-evidence verification

Evidence class: **Static + Ran reconstruction over retained raw results; no new
model timing run.** There are no new correctness findings. The frozen custody
hashes remain unchanged from the approved premeasurement cut.

Reviewer-owned `artifacts/independent_timing_reconstruction.py` independently
parsed every raw stdout file and measurement JSON, rather than trusting
`timing/summary.json`. Its byte-retained result is
`artifacts/independent_timing_reconstruction.json`; all checks pass.

- All 30 declared processes exited zero with empty stderr and contain exactly 32
  day rows: 960 independently reset 86,400-second diagnostic days total. Regime,
  reset identity, day index, completed duration, stable checksum, and
  `carrier=3*(accepted+rejected)` pass on every row.
- Raw stdout fields exactly match the retained measurement JSON. The declared
  regime rotation and alternating mode-pair order are preserved. Every paired
  observations-on/off process has byte-equal physical state, ledgers, checksum,
  and original adaptive counters; every paired per-day checksum also matches.
- CPU normalization was independently recomputed from child user plus system CPU
  divided by 32. Internal wall was independently recomputed from emitted
  nanoseconds divided by 32, and process wall from launch-inclusive nanoseconds
  divided by 32. All 90 normalized metric samples match the retained records.
- Independent medians reproduce primary observations-off costs in microseconds
  per diagnostic day: snow-free `669.4375 / 635.4149375 / 676.04309375`,
  persistent `24304.625 / 24271.6688125 / 24316.33990625`, and transition
  `79560.28125 / 79532.9183125 / 79574.84259375` for CPU/internal wall/process
  wall, respectively.
- The CPU comparisons are reproduced exactly: snow-free is `1.338875` times the
  descriptive 500-us representative mean; persistent is `32.4061667` times its
  750-us strict allocation; transition is `31.8241125` times its 2,500-us
  allocation. The snow-free comparison remains descriptive, not a new hard
  regime ceiling.
- All five-sample paired observation-overhead arrays and their reported median
  CPU differences (`57.9375`, `328.03125`, and `1147.125 us/day`) are reproduced.
  No observation overhead was subtracted from primary costs.
- All six assumed-weight mixtures were independently recalculated for CPU,
  internal wall, and launch-inclusive process wall. Their 365,250-OFE-day century
  scalars, mean/century margins, synthetic bounds, allocation ratios, and edge
  feasibility records match. Because even snow-free is above 500-us CPU and both
  550-us wall comparisons, no nonnegative mixture of these three measured
  medians has a feasible target interval.
- The all-snow-free conditional projection independently reproduces
  `244.512046875 CPU s`, `232.085305922 internal-wall s`, and
  `246.924739992 process-wall s` per adopted ten-OFE-century scalar, all above
  their retained comparisons. The other five conditional mixtures also match
  the retained arithmetic.
- Accounting remains truthful: workload weights are labeled assumptions,
  observed native weights remain `UNESTABLISHED`, model-only CPU is not
  separately measured, and representative production remains `NOT_QUALIFIED`.

Independent timing script SHA-256:
`fc9dcfa0a97eff049b4c47fb1b16ae671162c742e8d10616a81d27ad309452ea`.
Result SHA-256:
`6f92500412f4bbdfdbd03c4def1ef85daa1abb59bf9cf6809dcd6eeb8c7aa45c`.
Raw summary SHA-256:
`19c3482a9c5547a94d5317be506b358c8993bb849731c6867f4325aa9ea097e7`.
Conditional accounting SHA-256:
`1a6101345acdaf5f10faea3cf8449b056e1c52dbf9db3cfc29e33b9856262edf`.

### Final residual risk and verdict

The measurements are valid for the frozen synthetic diagnostic, but they do not
measure chronological state evolution, representative native regime frequencies,
integrated model CPU, scaling, or full-model RSS. Process CPU includes startup and
output, and internal wall is not CPU. Those limits prevent a universal
infeasibility claim, but they do not soften the measured component-cost misses.

**FINAL CORRECTNESS VERDICT: APPROVED AS A SCOPED NEGATIVE COST RESULT.** The
three-regime campaign, per-day predicates, non-interference control, endpoint
reconstruction, and conditional accounting are internally correct and complete.
Every measured synthetic component median misses its applicable/descriptive CPU
comparison, and even the cheapest measured regime misses the representative CPU
and wall comparisons. No complete-model production, scaling, memory, release, or
science-authority acceptance is granted.
