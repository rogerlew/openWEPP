# Practical seasonal stability

## Objective and production constraint

Owner adopts the next direction after the zero-snow/timestep study: establish
seasonal output stability around practical numerical settings, then assess the
path to authentic coupled production measurement. Entry clean main1b3beb71c in
/workdir/openWEPP-ecohydrology-reset. This package executes the seasonal stability
step and a bounded static readiness assessment for coupled measurement; it does
not silently activate a diagnostic as production physics.

Retained targets: representative completed OFE-day500us CPU/550us wall, native
ET250us included; frozen750us/mixed1500us/transition2500us CPU; ten-OFE-century
182.625CPU s/210wall s; scaling12x/2.2x; RSS128MiB+16MiB/OFE. Prior synthetic
component medians at multiplier1e6/cap900:82/177/264us CPU for snow-free/persistent/
transition. These exclude nativeET and other production work. Production cost
and default cutover remain unqualified.

## Authorized scope and checks

Reuse the previous committed diagnostic binary and equations unchanged. Author
package-local Python protocol, collection and analysis only, plus active/history
navigation. Preserve previous failures and exact source/build provenance. No
Rust/production/contract/dependency/branch/default/push changes. Practical budgets
are explicit numerical sensitivity criteria, not new canonical science authority
or claims of accuracy against observations or legacy WEPP.

Read root/package instructions, author/orchestrator role, science authority
boundary and testing strategy. Prior diagnostic science, guards and tests remain
binding and unchanged. Reuse hash-identical Rust build/tests evidence. Selected
new checks: strict record parsing/identity/failure classification, synthetic
negative comparison tests under Python -O, exact operand-based closure and
independent arithmetic, raw subprocess clocks, frozen source/input evidence,
terminal diff reconciliation, two independent correctness and QA reviews.
No full-workspace or release campaign is selected for package-local analysis;
production integration would trigger its own acceptance before activation.

## Execution and prospective design

One frozen seasonal matrix after methodological decision and parser checks.
Use unchanged90-day carried chronology and synthetic forcing. Proposed matrix:
1e3/1e4/1e5 multipliers crossed with60/225/900s trial caps; two practical candidates
1e6/cap900 and1e6/cap3600. A named science adviser resolves reference-resolution
and endpoint/event interpretation before freeze. Proposed practical budgets:
0.1mm all water stores,0.1K temperatures,0.01fraction cover,1mm signed/gross
cumulative phase. Exact comparisons and threshold margins remain DRAFT until
advice and independent preflight review; no result-bearing execution yet.

Preserve domain/closure/typed guards. Failed cells remain failed and are not
rerun into success. No result-driven matrix/threshold/forcing changes. At most
one infrastructure-only continuation, preserving completed raw cells. Two failed
correction cycles or60active minutes triggers internal reassessment, not automatic
handoff. No owner time limit was specified. Parent orchestrates, one implementer
owns Python tooling; two independent reviewers own complementary terminal review.
At most two active children, no nested delegation; reviewers must not execute
simulation runners. Parent alone launches result-bearing simulations.

Current state: COMPLETE as a bounded synthetic seasonal sensitivity study.
All 11 trajectories (5 new, 6 immutable reuses) and 990 daily rows are analyzed
and independently accepted. Production and subdaily event qualification remain
open; no default activation occurred.

## Adopted premeasurement scientific design

Static design advice by /root/seasonal_design (not an acceptance reviewer) is
adopted before results. Exactly11 scientific cells: multiplier1e3/1e4/1e5 crossed
with60/225/900s caps, plus1e6/cap900 and1e6/cap3600. Reuse six exact matching
prior90-day records after hash/scientific-input validation; execute only the five
new cells. Preserve their old clocks and provenance; no new timing population
is constructed from different scheduling epochs.

Designated comparison trajectory R=(1e3,60s). Inner reference square consists of
{1e3,1e4}×{60,225s}; all four must complete. For each observable and metric, U is
the maximum discrepancy over all six pairs of the inner square. Require U<=0.2B.
Candidate E is discrepancy againstR; require E+U<=B for every metric. U is observed
reference spread, not a proven bound on true error. Failed/missing resolution
is UNRESOLVED; never substitute a passing reference. This square tests independent
cap and tolerance refinement plus their interaction. Report outer-grid edges,
reversals and plateaus without fitted order or continuum extrapolation.

Budgets B: snow/litter-liquid/litter-ice separately0.1mm; common/soil temperature
separately0.1K; fractional cover0.01; each signed phase ledger and gross melt/
refreeze separately1mm. State metrics are maximum daily endpoint differences.
Phase metrics include both maximum daily increments and maximum cumulative
prefix differences. Report cycle-end and final signed differences too. Do not
sum storage/temperature differences as cumulative drift. Report rawWmax and
existing shared-depletion mass-consequence discrepancies; rawWmax is not a store.
These practical exploratory budgets are ten times the previous tight panel for
water/temperature/cover and phase; a fivefold observed-reference margin replaces
its tenfold margin. This is a new owner-authorized practical sensitivity study,
not retrospective relaxation or repair of the previous failed references.

Freeze covered_endpoint=(cover>=0.01). Report counts and sampled sequence changes,
reference agreement and candidate disagreement. If the reference square differs
in classification, endpoint classification is UNRESOLVED. Matching classifications
prove only sampled endpoint agreement, not continuous duration/crossing uniqueness.
Exact creation/exhaustion, omitted counts and truncation remain visible; truncated
subdaily event comparisons remain UNRESOLVED even when numeric screens pass.

Scientific execution allowance: five new90-day simulations only after frozen
protocol/scripts and focused checks. Six prior records are immutable input reuse.
All result-bearing launches belong to parent; workers/reviewers never launch them.
Reusing hash-identical prior source/binary and18/17 Rust tests avoids an unnecessary
rebuild; Python/parser/comparison checks and independent closure remain required.

## Coupled production measurement readiness

Static: /root/seasonal_readiness inspected current source and canonical gap
registers at1b3beb71c; parent checked the decisive excerpts. Current configured
forest phenology feeds growth state in
`crates/openwepp-runner/src/hillslope/direct_publication/day_input_and_helpers/00c_day_input_builder_impl.rs:1053`;
this is not the full native C3 owner. The daily executor still calls direct
surfaceET/root-uptake/snow-coupling spans at
`crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1568`.
No full native vegetation crate is present in the current crate inventory.

The binding obstacles to authentic coupled timing are concrete:

- `SC-VEGETATION-001` gaps001/008 require native typed configuration/state,
  scheduler, registry and real consumers; gap024 retains continuous zero-ground-
  snow model selection as missing authority. Existing configured phenology does
  not satisfy these obligations.
- `SC-LANDSURFACEENERGY-001` gaps004/005/007 retain missing first-class receiver
  state/ledger/scheduler/consumer and unresolved zero-snow fractional-cover/thermal
  authority. The diagnostic common-temperature model remains a candidate.
- `SC-SNOWENERGY-001` gap011 retains CoE as current production melt generator.
  Its native revision14 accuracy text still specifies60s maximum and much tighter
  admission. This package's900s/practical settings cannot enter production until
  explicitly reconciled in canonical authority with scientific review.
- Prior admitted-input search identified no complete target C3 state/configuration,
  explicit stratum exposure/forcing and receiver inventory set. This is a bounded
  inspected-fixture gap, not a claim that no suitable external data exist. Caller-
  explicit configuration is required; calibration absence alone is not a reason
  to block diagnostic execution of admitted physics.

Thus no honest full-native coupled timing can be obtained by adding prior leaf
and snow timings or relabeling legacyET. The minimal next integration sequence is
canonical continuous-cover/thin-snow/receiving-soil admission (including practical
numerics), typed caller state and exact-once ledgers/receivers, a focused coupled
snow-free consumer measurement, then snow regimes and authentic hillslope/run
coverage. These are identified prerequisites; this analysis-only package does
not implement or activate them. Production cost, scaling/RSS and default cutover
remain unqualified regardless of the seasonal numerical screen result.

Preflight correctness /root/regime_correctness accepts the square/spread design
subject to concrete tooling verification before execution: for every phase
ledger, daily metric=max_d|a_d-b_d| and prefix metric=max_d|sum_(j<=d)(a_j-b_j)|
on aligned days. Daily endpoint classification is independent: inner-square
sequence mismatch=>UNRESOLVED; otherwise candidate sequence is MATCH or DISAGREE.
Numeric PASS cannot erase DISAGREE or create a combined stability PASS. Exact
reused prior chronology indices are120,122,124,126,130,131, each bound to original
scientific inputs, binary, argv and raw record hashes. No rerun/substitution or
cross-epoch cost ranking is permitted. These requirements are accepted before
measurement and assigned to the tooling implementer.

Tooling preflight (before any new simulation) exposed implementation defects:
wrong shared-history operand, incomplete cycle reporting, unresolved-reference
status conflation, missing-custody admission, state-budget key mapping, and
Python assertions stripped by optimized execution. Parent assigned corrections
and explicit end-to-end synthetic tests to the same implementer. Initial claimed
optimized-check PASS is not acceptance evidence because assertions were disabled.
No scientific result was produced under this draft; adopted predicates remain
unchanged. Independent reviewers will verify the corrected execution surface.

Correctness preflight further requires terminal state/ledger finiteness and
identity against final daily output, header aggregate/event-kind consistency,
a numeric protocol cover threshold with boundary tests, and an actual analyzer
entrypoint check. A resolved reference-square plus candidate endpoint DISAGREE
is a known disagreement (combined FAIL); only missing/ambiguous reference
classification is UNRESOLVED. These clarify implementation of the adopted
endpoint distinction before results. Same implementer owns fixes; same reviewers
verify them. No real new simulation has run during tooling repair.

Parent integration completed the remaining parser/analysis corrections: exact
protocol endpoint threshold and boundary test; coarse-to-fine trend orientation;
rolling checksum/work totals, terminal cover/volume, external/source/surface
ledger and retained event-kind identities. Explicit -O-safe below/equal/above
reference/candidate budget checks and12 terminal poison cases pass, as does
actual analyzer main on temporary synthetic data. The29-input custody binds
current scripts/protocol and unchanged prior binary/source/build/tests plus six
raw reused records. Durable check log: [tooling checks](artifacts/tooling-checks.log).

A server restart interrupted preflight only. On recovery parent confirmed no
results directory or active diagnostic process, all29 custody hashes matching,
and retained check success. No scientific cell ran or was retried. Same
independent reviewers are verifying this stable premeasurement cut.

## Executed seasonal result

Both independent reviewers cleared the final29-input cut before launch. Parent
executed exactly five fresh90-day trajectories once; all completed. Six committed
prior trajectories were revalidated and reused without relaunch or byte changes.
[Run log](artifacts/study-run.log), [result index](artifacts/results/index.json)
and [analysis](artifacts/analysis.json) retain all11cells/990daily rows. There was
no scientific failure, retry, reference substitution or post-result retuning.
The server interruption consumed no scientific execution allowance.

All11 configurations pass every predeclared numerical screen. All four inner
reference trajectories complete; maximum observed reference spread is0.00012905mm
across stores,0.00023917K across temperatures,9.75e-8fraction cover, and
0.00012905mm across cumulative phase ledgers. These are well below the20%-of-budget
resolution limits. This establishes useful observed sensitivity under the fixed
synthetic chronology, not an upper bound on physical/numerical truth error.

| Practical setting | Max store E (mm) | Max temperature E (K) | Cover E | Max cumulative phase E (mm) | Max water difference (%) |
| --- | --- | --- | --- | --- | --- |
| multiplier1e6,cap900s | 0.00065708 | 0.00121779 | 3.9301e-7 | 0.00065708 | 0.07728 |
| multiplier1e6,cap3600s | 0.00277949 | 0.00515132 | 1.3199e-6 | 0.00277949 | 0.32841 |

E is discrepancy against designatedR, not physical error. With reference spread
added, the900s setting's worst store/temperature/cover/cumulative-phase screens
are0.00078613mm/0.00145696K/4.9051e-7/0.00078613mm, against budgets
0.1mm/0.1K/0.01/1mm. The3600s setting gives0.00290854mm/0.00539049K/
1.4174e-6/0.00290854mm. Daily phase-increment screens also pass independently.
Cycle30/60/90 signed state and cumulative phase differences are retained; no
storage/temperature sum is mislabeled cumulative drift.

RawWmax differences are large (about259389 at900s and950155 at3600s), while
shared-depletion mass-consequence discrepancies are3.67e-6mm and1.31e-5mm.
Raw history is reported, not treated as a water-store discrepancy. The96
per-metric grid trends include78 nonincreasing-error-on-refinement observations,
17 reversals and1 nondecreasing observation. These exact three-level descriptions
are not proof of monotonic convergence or a fitted convergence order.

All daily cover classifications match, but every sampled endpoint is below0.01:
maximum endpoint cover is0.000223835. Thus the endpoint result has no observed
threshold-crossing coverage and cannot establish seasonal snow duration, persistent
snow/deep-pack accuracy, unique creation/exhaustion, or subdaily event timing.
Across the11trajectories,111276 creation/exhaustion boundaries are counted,
4214 records retained and107062 omitted;65daily records are truncated. Every
candidate/reference event comparison remains UNRESOLVED_TRUNCATED. Nothing was
rerun with a shifted threshold or a different forcing to manufacture coverage.

Retained prior one-day CPU medians at multiplier1e6/cap900 are82.19/176.56/263.69us
for snow-free/persistent/transition; at3600s they are64.44/122.37/286.94us. These
are the earlier three-replicate measurements, unchanged. New chronology process
clocks are retained separately and are not pooled into timing samples or ranked
as a new production benchmark. NativeET and whole-OFE/run work remain excluded;
500us/550us representative and all regime/run/scaling/RSS targets remain open.

## Direction supported by this result

Practical seasonal numeric sensitivity is no longer blocked by the earlier
ultra-tight reference failures for this synthetic case. Preserve those failures
as historical limitations; do not continue tightening merely to obtain a passing
reference. The900s/multiplier1e6 setting is a useful next integration study anchor
because it passes both this seasonal screen and earlier one-day panels with
promising component cost; it is not a newly authorized production default.

Next owner-adopted package should reconcile canonical continuous-cover/thin-snow/
receiving-ground authority and practical numerical admission, then implement the
first typed coupled consumer with native vegetation and exact-once receivers.
Use its real coupled execution to measure nativeET plus snow/energy and remaining
OFE overhead against the retained budgets. Add meaningful event/forcing coverage
at that integration boundary; this all-below-threshold daily classification is
not a substitute. No solver elaboration or new tolerance sweep is justified solely
by this package's successful practical output screen.

## Terminal checks and retention

Ran: parent .venv optimized-Python tooling checks (real reused/typed-failure
samples, synthetic full analyzer entrypoint, exact scientific predicate boundaries,
malformed stdout/taxonomy/identity and terminal poison rejection), Python compilation,
exact five fresh trajectories, complete11-cell analysis,29 input hashes after
execution, and whitespace checks. Reused: exact committed numerical binary/source
and18observed/17default Rust-test evidence from the prior package. No Rust or
production change occurred, so no rebuild or full workspace/release campaign was
run. Independent conservation reconstruction of all new and reused results is complete
as recorded below; prior evidence alone was not used to satisfy that requirement.

Terminal intended diff is this new package plus active/history navigation only.
No changes to previous packages, numerical physics, canonical authority, production
paths, dependencies or defaults. Required source/build/binary and six original
raw trajectories remain in their committed predecessor package; custody.json
binds their exact bytes. This package retains all five new raw outputs, clocks,
analysis/protocol/check source, run/check logs and independent review evidence.
Repository owner retains them until explicitly superseded under storage policy.
No new Nix pin or disposable required artifact was created. Local commit only;
remote publication is not part of this package.

Ran: /root/regime_qa completed terminal independent QA, verified11cells/990days,
six immutable reuses,29input hashes, all16 observed-reference-spread metrics,
event totals and narrative. No mixed-epoch timing population is constructed.
[QA review](artifacts/qa-review.md) accepts the bounded synthetic sensitivity
conclusion and retains all preflight findings/fix verification. The same reviewer
verified fixes; no further verifier wave is required.

Ran: /root/regime_correctness independently reparsed all five fresh and six reused
raw trajectories without importing producer runner/analyzer code. All 990 daily
rows, U/E metrics, predicates, cycle values, shared-history operands, classifications
and trends match the retained analysis. Maximum closure residuals: water
1.0523e-11 kg/m², system enthalpy 9.3965e-6 J/m², soil ledger 1.5538e-6 J/m²,
phase 1.3498e-13 kg/m² and gross-liquid reconciliation 1.2213e-15 kg/m².
[Independent reconstruction](artifacts/independent_final_reconstruction.json) and
[correctness review](artifacts/correctness-review.md) retain source and evidence.
The same reviewer verified all accepted preflight fixes. Both reviewers are
independent of the designer, implementer and parent integration edits. No blocking
finding remains.

## Disposition

COMPLETE — the authorized practical seasonal sensitivity study and static coupled
readiness assessment are executed and independently accepted. All eleven
configurations pass the frozen numeric screen; matching endpoint classifications
have explicitly limited coverage. Earlier ultra-tight reference failures remain
unchanged. No physical/legacy accuracy, subdaily event convergence, production
runtime, full hillslope/watershed release or default cutover is claimed.

The next supported direction is canonical model/numerical admission and the first
authentic coupled native consumer, with event/forcing coverage and completed-path
cost measurement. This package does not silently implement that successor.
Source and evidence are preserved in a scoped local commit; no push performed.
