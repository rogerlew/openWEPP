# Snow-regime production cost accounting

## Measured outcome

Ran the frozen campaign:30 processes,960 completed86400s reset days, all
predicates and observation-mode physical equivalence passed. Primary costs use
observations disabled; medians of five32-day processes per regime:

| Synthetic regime | CPU ms/day | Internal wall ms/day | Process wall ms/day | CPU reference | Ratio |
| --- | ---: | ---: | ---: | --- | ---: |
| Snow-free | 0.66944 | 0.63541 | 0.67604 | 0.500ms representative mean only | 1.339 |
| Persistent cold thin snow | 24.30463 | 24.27167 | 24.31634 | 0.750ms strictly frozen allocation | 32.406 |
| Phase transition | 79.56028 | 79.53292 | 79.57484 | 2.500ms transition allocation | 31.824 |

CPU includes process startup/setup/output; model-only CPU was not separately
measured. Internal wall excludes output. These are diagnostic component costs,
not integrated production costs. Actual representative native regime frequencies
remain UNESTABLISHED. Even the cheapest measured fixture exceeds the500µs CPU
and550µs wall representative targets, so no nonnegative mixture of these three
measured medians meets those targets. This is a conditional result for these
fixtures, not proof every real production workload is infeasible. No scientific
tolerance or cost target was relaxed; production/default activation unchanged.

## Objective and retained production targets

Owner authorized snow-free, persistent-snow and transition-day cost accounting.
Practical completed-run production runtime is the primary constraint. Retain
500µs CPU/550µs wall per completed OFE-day for representative10+OFE runs,
250µs CPU native ET included, strict/mixed/transition allocations750/1500/2500µs
CPU, ten-OFE century182.625CPU s/210wall s, scaling T10/T1<=12 andT19/T10<=2.2,
RSS<=128MiB+16MiB/OFE. No target is relaxed. An isolated transition exceeding its
allocation alone is not a completed-run production verdict.

Prior frozen unresolved-snow/litter/soil diagnostic measured79.653ms CPU per
transition diagnostic day. Snow-specific branches skip at zero snow, but litter,
soil and the adaptive controller continue. Snow-free and persistent-snow costs
were unmeasured at entry; the table above supplies the completed measurements. Native coupled full-model runtime remains unqualified.

## Scope, source and prospective acceptance

Source main b759621c3, clean at entry; work only in
/workdir/openWEPP-ecohydrology-reset. Reuse the independently reviewed diagnostic
from 20261208-fractional-snow-thin-snow-coupled-feasibility-001. Keep its physical
carrier, equations, conserved state, adaptive method and all accepted accuracy
operands unchanged. Add only explicit regime fixtures and observational cost/
branch/time accounting in a new package-local copy. No production/default,
canonical science, dependency, workspace membership or numerical-method changes.

Measure three predeclared synthetic fixtures on the same executable/toolchain:
- Snow-free: no ground snow or snowfall throughout; unfrozen litter/soil initial
  temperatures, positive exposed heat. Verify zero snow-source/snow-surface work.
- Persistent thin snow: positive unresolved snow throughout under cold forcing;
  no phase-transition claim. This is not a resolved/deep snowpack benchmark.
- Transition: preserve the previous transition fixture exactly; report actual
  phase changes and snow occupancy rather than infer regimes from its name.

Inputs are ASSUMED_FOR_EXECUTION/DIAGNOSTIC_ONLY. Freeze exact values, regime
predicates, source/binary and protocol before measurements. Actual snowfall,
accepted-path snow occupancy, creation/disappearance and phase changes must be
observed; no air-temperature proxy. Separate attempted work (including rejected
trials) from committed physical time/ledgers. Preserve source-consumption rollback.
Cost counters must not alter error control or accepted scientific trajectories.

One planned campaign: five paired processes per regime in each observation mode
(on/off),32 completed86400s diagnostic days per process, zero warmup:30 processes
total. Interleave regimes in a fixed rotating order and alternate mode-pair order. One focused
correctness reproduction and independent reviewer reproduction are authorized;
retain first failures and correct them before freeze. No benchmark-driven retuning.
Process CPU includes startup/output, internal wall excludes formatting. Retain all
samples, counters, completed-day denominators and source identities. No subtraction
of the earlier one-OFE39.961µs baseline as available headroom.

Production accounting must distinguish measured diagnostic cost from full-model
cost: use measured regime costs and conditional fractions to compute weighted
component CPU/wall and ten-OFE-century projections, exact day-count assumptions,
threshold fractions and remaining required budget. Seek actual workload-frequency
records; use them only with documented domain/source/coverage. If no representative
native records exist, report conditional mixtures and bounds, not invented weights
or a production qualification. Do not add incompatible legacy and native costs or
assume overlapping owners are additive. Whole-run/scaling/memory remain unqualified
without authentic native integration evidence.

## Checks, review and execution

Read applicable instructions before new surfaces. Reuse unchanged primary science
and independent reconstruction evidence from the committed prior package. Run
focused Rust tests, formatting, standalone warnings-denied Clippy, exact old-fixture
non-clock output comparison, per-regime independent mass/enthalpy reconstruction,
regime/branch predicates, frozen timing and independent mixture arithmetic.
Two existing independent reviewers inspect consequential regime/accounting claims;
same reviewers verify fixes. No full workspace run or dependency audit is triggered
unless scope actually changes production, authority, dependencies or policy.

No owner time/run stop beyond this declared campaign. Internal reassessment after
2 failed corrections/60active minutes is not an owner handoff. Execute through
checks and truthful disposition. One source writer, max2 children, no nested agents.
Initial write set this package and active/history navigation. Parent owns integration,
records and timing; implementer extends diagnostic; read-only explorer seeks workload
frequency evidence. No new branch/worktree, push or cache cleanup requested.

Current state: COMPLETE — independently accepted isolated cost-accounting
study with negative budget comparisons; production qualification remains held. Science implementation remains diagnostic-only; calibration NOT_APPLICABLE,
identifiability NOT_ASSESSED. Frozen source/inputs/binaries/evidence will remain here;
no package-specific Nix pin yet. Prior package remains immutable evidence.

### Workload evidence recovered

Read-only extraction and parent JSON verification found a73-day runtime snow trace
with positive snow after every day (one initial snow-free boundary), and a separate
2191-day selected inactive single-OFE cost run averaging39.961µs CPU/day. Neither
joins representative native regime occupancy to completed-run cost. Exact paths,
hashes and admissibility limits are in artifacts/workload-evidence.json. Do not
use the73-day selection as population weights or add the old inactive runtime to
the new component. Production weights remain UNESTABLISHED.

The frozen accounting protocol declares six conditional mixtures and a365250
OFE-day ten-OFE-century scalar normalizer. These are projections of the measured
synthetic cases, not chronological simulations, measured scaling, or empirical
regime averages. Every timed day restarts from its declared initial state. This
limits how directly results can be transferred to long-running production states;
that limitation remains explicit even if a sample passes a budget.


Before any measurements, the protocol adds an observation-overhead control:
compile the same source with new observation updates enabled and disabled. The
original adaptive counters remain enabled in both. Physical outputs and original
counts must match exactly. Use observations-off costs for primary accounting;
observations-on supplies accepted-path regime/branch evidence and a measured
overhead comparison. This is not a change to the solver, its guards or accuracy.

### Pre-measurement corrections

Parent and independent correctness review found persistent-snow initialization
overrode cover(0.25) with0.25 despite S=0.25 and Wmax=1. This violates the
predeclared cover/history relation. Restore the assigned initial cover and retain
failed fixture logs in artifacts/failed-fixture-attempt; no timing campaign had
started. The original transition remains unchanged. Phase counters describe
numerical suboperations with phase-mass changes above1e-9kg/m², not unique or
exhaustive physical events. Accepted snow occupancy samples source/heat states
of committed fine steps; it is not a continuous-time root-location proof.

QA's initial source-in-progress HOLD identified incomplete CLI, fixture, paired
protocol, allocation mapping, wall projection and per-day records. These are
implemented prospectively and return to the same reviewer before timing. The
snow-free reference is the500µs representative mean, not a newly adopted750µs
ceiling. Parent corrected runner reset identity to match emitted fixture IDs.

Focused execution passed:10 default tests,11 observation tests, rustfmt and
standalone warnings-denied Clippy in both modes. A localized documented
argument-count allowance preserves explicit trial/observation ownership in the
diagnostic; no blanket lint suppression. Failed compile/lint/fixture evidence
is retained. Parent rebuilt both binaries with the prior exact optimized flags
(codegen-units1, overflow checks enabled), then refreshed all six functional
outputs. The unchanged transition checksum is6521398806942098498 with
391650carrier calls,65512accepted and65038rejected trials/day.

Correctness review also found Python assert guards could disappear under
optimization. Both accounting scripts now use explicit RuntimeError checks.
Ran Python -O: six valid functional outputs accepted;18 malformed missing-day,
wrong-reset and wrong-duration records rejected. Source/input/script/build and
binary identities are frozen in artifacts/experiment-custody.json. No timing
started before these corrections.

## Conditional production accounting and remaining gap

[Raw campaign summary](artifacts/timing/summary.json) retains all five samples
per regime/mode, all30 process records and960 day records.
[Conditional accounting](artifacts/conditional-accounting.json) includes CPU,
internal wall and launch-inclusive wall for every case, budget margins,
synthetic bounds and edge feasibility. These weights are assumptions:

| Snow-free / persistent / transition | Mean CPU ms/OFE-day | Ten-OFE-century CPU seconds |
| --- | ---: | ---: |
| 100% / 0% / 0% | 0.66944 | 244.51 |
| 90% / 9% / 1% | 3.58551 | 1309.61 |
| 75% / 20% / 5% | 9.34102 | 3411.81 |
| 50% / 45% / 5% | 15.24981 | 5569.99 |
| 0% / 100% / 0% | 24.30463 | 8877.26 |
| 0% / 0% / 100% | 79.56028 | 29059.39 |

Century projection multiplies365250 OFE-days (10×100×365.25); it is a scalar
projection, not executed chronology or scaling. Retained century limits are
182.625CPU s/210wall s. All-snow-free projected internal wall232.09s also
misses that wall target. Representative integrated cost, T10/T1, T19/T10,
full-model RSS and production readiness remain NOT_QUALIFIED.

Snow-free has zero attempted snow-source and snow-surface evaluations and
86400 accepted snow-free seconds, but still13365 carrier evaluations/day
(2799accepted,1656rejected trials). Persistent snow has108531 evaluations
(18576accepted,17601rejected), positive snow at all observed accepted states
and zero phase-change suboperations above tolerance. Transition has391650
evaluations (65512accepted,65038rejected),73328 above-tolerance phase-change
suboperations; snow remains positive throughout observed accepted states, with
no creation/exhaustion boundary. Thus these regimes separate phase activity,
not simply snow presence.

Observation-on minus off median paired CPU differences are57.94µs snow-free,
328.03µs persistent and1147.12µs transition. Both raw distributions and wall
differences are retained; no overhead is subtracted to invent a production cost.
The shared host was not frequency-pinned; five-sample ranges are observations,
not confidence intervals. The frozen protocol's RSS prose says five children;
actual campaign and runner maximum include all30 children. RSS remains a
cumulative child high-water observation, not a full-model memory acceptance.

The next technical direction is bounded solver-cost reduction with unchanged
science/accuracy: profile and reduce litter/soil adaptive work on snow-free days
as well as persistent/transition work. Snow gating alone cannot recover these
measured gaps. Future production qualification needs representative chronological
native integrated runs with joined regime frequencies and cost; no assumption
about climate frequency substitutes for that evidence. This recommendation does
not start another implementation package.

## Terminal reconciliation and evidence custody

Final scope is one new package plus active/history navigation. No production
crate, canonical contract, solver method, tolerance, dependency, default route
or workspace membership changed. Applicable focused checks and diagnostic
reconstruction ran; full-workspace correctness, authentic integrated-model
campaigns and release qualification were NOT RUN because this package changes
only isolated experimental code/evidence. Production obligations remain held.

Raw first failures, all timed stdout/stderr/measurements, final source and both
executables are retained in this package. Source is entry main b759621c3 plus
this scoped diff, with exact frozen hashes in
[experiment custody](artifacts/experiment-custody.json). Existing pinned dev
flake used; no new environment GC root. Repository owner retains this source
and evidence until superseded reproducibility and explicit retention review
permit release. Generated out-of-package Clippy executable was removed.

Whitespace check passes for maintained source and records. Unmodified raw test
logs retain trailing blank lines emitted by the tools; the full diff whitespace
check reports those only. Raw evidence was preserved rather than reformatted.
Independent reviewers are /root/regime_correctness and /root/regime_qa, neither
authored the diagnostic or accounting. Their original findings, same-reviewer
fix verification and final verdicts are retained in
[correctness review](artifacts/correctness-review.md) and
[QA review](artifacts/qa-review.md); independent endpoint reconstruction is in
[reconstruction evidence](artifacts/independent_reconstruction.json).

## Disposition

COMPLETE: requested three-regime accounting, fixed paired campaign, independent
conservation and timing/arithmetic reconstruction, same-reviewer fix verification
and terminal scope reconciliation all passed. Both reviewers approve the bounded
negative cost result. [Independent timing reconstruction](artifacts/independent_timing_reconstruction.json)
checks all30 processes/960rows, both wall definitions, CPU normalization, all
six mixtures, century projections, allocation ratios and feasible-edge intervals.
Measured synthetic costs fail the retained comparisons; production practicality
remains unqualified. No successor implementation, default cutover or push is
part of this disposition.
