# Final native solver/controller optimization before adoption

## Status and owner boundary

FINAL OPTIMIZATION ATTEMPT CONCLUDED; prior implementation retained for adoption.
Repository-wide closure remains blocked by inherited dependency advisories.
2026-12-10, on main (base `03f75e3f0`) in
`/workdir/openWEPP-ecohydrology-reset`. The owner explicitly requested execution.
At entry, changes comprised the scaffold and navigation entries. Scope covered
implementation, verification, measurement and adoption handoff; no push or
default activation was authorized in this package.
The owner adopted the integrated solver/controller direction and explicitly said:
“this should be the last optimization attempt moving on.” The owner clarified:
“this isn't a go or no-go work-package. this is a final attempt at optimization
before adoption.” This clarification supersedes the initial feasibility-gate
framing of this scaffold.

This is the final optimization package in this sequence. On execution, carry one
integrated design through implementation, verification, the declared campaign and
an adoption handoff. Adoption is the selected direction, not a decision reopened
by this package's timing results. Internal checkpoints do not require serial owner approvals.
Do not stop after landing one change, but do not respond to the final cost result
by opening another optimization package, renaming this effort or introducing
another solver family. No automatic successor optimization is authorized.

Moving on means adopting the best scientifically valid implementation from this
attempt and proceeding with functional hillslope/watershed delivery. Preserve
correctness, native vegetation ownership and native snow/energy ownership in the
intended default release; ecohydrology remains deferred. Correctness defects must
be repaired before adopting affected behavior. A performance-target miss alone
must not turn this package into a no-go, postpone adoption or start another
optimization round. Keep measured costs and target misses explicit; do not label
a missed target PASS or hide runtime limitations. This is the owner's specific
direction for this final attempt, overriding a cost-gated adoption interpretation.

## Execution outcome

The elementary solver/admission and actual chronological C+2F replay are now
integrated in the package prototype. Historical fixed-support admission is not
used by the adaptive trajectory. Default production remains unchanged.

Ran: focused-crossings-development-7 PASS for both actual 60-second warming/cooling
crossings, including independent physical comparison, fine stage residuals,
controller accounting, phase closure and event audit. Full debug/release prototype
checks PASS: 100 library, 16 support and 3 trajectory tests. The duplicate seven-day
libtest remains ignored; the declared external evaluator executed that campaign.
Strict Clippy/rustfmt PASS. Final exact 13-case fixed-support regression, 44
physical-value/smooth-derivative checks and actual adapter n=1/n=2/typed-failure
controls PASS. Scientific evidence limits remain below.

Candidate source is frozen, release SHA-256
f293d1c2c3bb9ef215bd951518edea8457654730e2beb3a5a42dcd92a809547c.
inputs/final-freeze.json binds 115 files, SHA-256
35e05d72fb2471d160c9c8d3c01c2ba1a2d12c155fddba3d65db30ed09563a8e.
All four final seven-day cases PASS including traced/untraced equivalence,
independent error/reference uncertainty, stage/controller/event audits and closure.
The first 24 hours of freeze–thaw had prior development exposure; the other three
cases had no chronological development execution. All eight baseline/candidate
cost workloads were measured with seven qualified batches each.
The adaptive candidate is 2.35–4.33 times slower than the unchanged native consumer;
it is NOT SELECTED for adoption. Retain the previously verified implementation
and proceed toward functional model adoption, with no further optimization round.
Production source/default remains unchanged. Exact-clean-commit workspace
formatting, strict Clippy and 2,580 correctness tests PASS; doctest command succeeds with zero defined doctests. Terminal reviews
accept the limited-domain evidence. Inherited dependency advisories remain FAIL;
no release/default activation or push is claimed.

Known discarded-prototype gap: EXP005 lacks its own certified receiverless
storage-capacity/NG-E003 route. This is NOT a missing implementation in the
selected unchanged production NativeGroundConsumer: V2 already handles capacity
support/crossings, localization, typed NG-E003 and atomic rollback. Its exact-cap
condensation control passes in the current full-workspace run. The final detached
seven-day experiment establishes only its tested snow-free/rain-free domain;
positive-snow and authentic hillslope/watershed integration remain unqualified.

## Final measured outcome and adoption handoff

Median CPU milliseconds per completed ground-column day; seven-day transactions,
seven batches, same host, profiling off. These are package driver / unchanged consumer
costs, not full OFE/ET/hillslope/watershed costs.

| Workload | Unchanged native consumer | Adaptive candidate | Candidate / baseline |
|---|---:|---:|---:|
| Dry warm | 4.4523 | 19.2677 | 4.328 |
| Wet warm | 7.9691 | 18.7012 | 2.347 |
| Frozen ground | 54.9866 | 135.2634 | 2.460 |
| Freeze–thaw | 62.9742 | 165.1249 | 2.622 |

These ground-only costs exceed the recorded per-day CPU budget benchmarks even
before ET. This is not a measured whole-application feasibility claim. Maximum
(E+U)/B across each seven-day comparison is dry 0.000657, wet 0.001082,
frozen 0.000987, transition 0.001911: all comfortably below 1, with unchanged
protected physical budgets. The new adaptive controller is accurate on the tested
domain but is a runtime regression; do not replace the native consumer with it.
This is selection among verified implementations, not a performance veto on the
owner's adoption direction. The prior 34.4%/27.3% fixed-support implementation gains
remain valid only at their original measurement boundary.

Adoption handoff retains the unchanged NativeGroundConsumer (base03f75e3f0) and
the earlier verified fixed-support optimization evidence. No fallback chain or
alternate production solver is introduced by retaining this isolated experiment.
Remaining functional integration: wire persistent ground state/forcing/receipts
into the hillslope day builder and watershed-owned hillslope runs, preserving
and re-verifying the selected consumer's existing receiverless-capacity/NG-E003
guards and rollback; resolve and integrate the native positive-snow/zero-snow
receiving boundary with exact-one vegetation and
snow/energy ownership. Ecohydrology remains deferred. Authentic multi-OFE scaling,
memory and whole-run costs are NOT_MEASURED because that native call path is not
wired. These are explicit adoption/integration obligations, not another automatic
optimization package.

Raw final evidence: artifacts/heldout-evaluation.json, heldout/,
chronological-cost.jsonl and chronological-cost-summary.json. Freeze and protocols
are unchanged after measurement. No production correctness, default cutover or
release qualification is claimed by this isolated experiment.

## Objective and recovered targets

Improve the single canonical adaptive numerical algorithm as far as this final
attempt supports, verify its accuracy and measure actual runtime for adoption.
Reduce total work per
simulated day by fixing estimator behavior and combining better initial guesses,
bounded Jacobian/factorization reuse and adaptive support selection. This is not
another campaign of storage/inlining changes or an attempt to match an obsolete
implementation's bit patterns.

| Boundary | Recorded optimization target |
|---|---|
| Representative completed OFE-day, 10+ OFEs | 500 us CPU; 550 us wall |
| Native ET share | 250 us CPU, included in whole-OFE cost |
| Strictly frozen / mixed / transition OFE-day | 750 / 1500 / 2500 us CPU |
| Ten-OFE century | 182.625 CPU seconds; 210 wall seconds |
| Scaling | T10/T1 <= 12; T19/T10 <= 2.2 |
| Memory | RSS <= 128 MiB + 16 MiB/OFE |

The [predecessor](../20261209-native-ground-radau-optimization-001/package.md)
measured full fixed-support CPU maxima of 10.252219 us warm and 11.524635 us
frozen, including preparation, materialization and checksum. At a hypothetical
48 supports/day these are 492.106494 and 553.182478 us ground-only, versus the
250/500 us remainders after ET: gaps of 242.106494 and 53.182478 us. Actual
completed-day/controller cost is NOT_MEASURED. Do not turn 48 supports into an
algorithmic requirement or substitute those projections for completed-day data.

The prior optimization reduced warm/frozen cost by 34.4%/27.3% with all 13
implementation-equivalence comparisons passing. Its local estimator still gives
warm FALSE_REJECTION (eta 12.0135, actual ~0.12035) and frozen TRUE_REJECTION
(eta 12.3520, actual ~1.05504). Protected 1800-second physical outputs pass;
that is distinct from local estimator qualification. No false admissions were
observed in that small matrix. Daily suitability is NOT_QUALIFIED.

## Scope and authority before implementation

The adopted technical direction is the preceding Astra recommendation as corrected
by the owner: final optimization before adoption, not feasibility approval. It
does not replace independent correctness review. This package may develop
and verify numerical changes, an adaptive chronological driver and measurement
adapters. Start with an isolated, default-off candidate and existing authoritative
physics. The deliverable is the verified implementation and concrete adoption
handoff. Default activation is the next integration step, not a performance-gated
choice; this optimization package does not itself execute activation.

SC-NATIVEGROUND-001 v6 EXP-004 permits same-method implementation changes only;
it does NOT currently authorize the new predictor, estimator or controller.
Execution must amend canonical experimental authority prospectively, add
contract-derived tests and record expected-red evidence before implementing
those changes. This scaffold is not the scientific specification or an authority
waiver. Design details must be frozen before result-bearing measurements.

Read the affected sections/dependencies of SC-NATIVEGROUND-001,
SC-LANDSURFACEENERGY-001, SC-SNOWENERGY-001, SC-SNOWFREEZE-001 and SC-SOIL-001
for actual coupled reach; include SC-VEGETATION-001 only where boundary/ET
ownership is touched. The snow-free ground contract alone does not authorize
snow-covered equations or snow creation/loss. Reuse the authoritative snow/energy
consumer and existing coupled fixtures; do not invent a proxy snow carrier to
obtain a cheap benchmark. Record any unavailable coupling as a concrete blocker.

Before numerical edits, record in this package the selected equations, state and
receipt ownership, regime predicates, solver call paths, component deletion map,
error norm/scales, estimator derivation, predictor, matrix reuse/invalidation,
event localization, retry rules, work limits and typed failure taxonomy. Apply
ADR-0044 and the numerical-solver architecture standard: one algorithm per
pre-iteration physical regime, no historical fallback chain. Jacobian refresh is
a specified component of that algorithm, not a separate rescue solver.

One integrated design may combine:

- A justified error estimator and allocation between supports and completed
  trajectory outputs; do not make the warm false rejection disappear merely by
  weakening a threshold or assume the frozen true rejection is an estimator bug.
- A physically admissible predictor and bounded matrix reuse with explicit
  invalidation on state/forcing/regime changes and failed nonlinear progress.
- Adaptive support selection with forcing/event boundaries, bounded rejection,
  exact-once source consumption and transactional rollback. Detect and handle
  phase, vapor-direction, snow appearance/disappearance and cap-onset events
  rather than accepting an uncertified crossing or stalling at equality.

Keep fixed-support predecessor binaries as comparison oracles outside candidate
admission/publication. Do not modify historical evidence. Inventory intended
write paths before execution; package-local prototype/tools/inputs/artifacts and
owning canonical contracts are anticipated. A default-off real-consumer adapter
is in scope only after its actual call path, required checks and deletion policy
are recorded. No unrelated physics, routing, ecology or dependency overhaul.

## Scientific acceptance and workload

Preserve the owner's protected limits: 0.1 K temperatures, 0.1 kg/m2 stores and
1 kg/m2 separate gross phase/directional vapor, with reference uncertainty U <=
0.2B and E + U <= B. Preserve independent energy/mass closure and dimensional
solver guards. Do not tighten continuous tolerances by default or tune acceptance
after seeing results. Exact identity remains for ownership, chronology and event
custody, not arbitrary floating-point equality.

Before measurement, freeze the mapping of these limits to endpoint, daily and
multi-day cumulative outputs, reusing applicable adopted temporal budgets. No
fresh per-step allowance that multiplies into uncontrolled cumulative drift, and
no newly invented stricter physical requirement. Raw conserved stores, separate
gross melt/freeze, directional vapor and cumulative transfers remain observable.
Declare operand units, area basis, signs and receipt provenance before edits.

Retain the 13-support matrix and independent 44-vector/selected-side derivative
controls as regression evidence, but do not require the new method to preserve
an old false-rejection classification. Recompute error/admission against independent
references; investigate every false admission and reject incorrect accepted output.
Use independent refinements with a checked uncertainty estimate; historical
4/2/1-second traces may be reused only for identical inputs and observables.

Add chronological workloads covering warm dry/wet ground, frozen ground,
persistent snow in the declared release domain, and transition days. Include
forcing jumps, condensation, phase changes, snow creation/loss and rollback
failure controls. Report shallow/resolved-snow coverage explicitly. Fixture names
are not evidence: record actual accepted-state occupancy and event chronology.
Synthetic workloads are DIAGNOSTIC_ONLY/ASSUMED_FOR_EXECUTION, not empirical
validation. Reserve independent evaluation cases before development tuning.

Each required regime must either complete with valid state/receipts and measured
cost or receive an explicit failed/unsupported disposition. Unsupported snow or
transition cases cannot be silently removed to claim full-domain correctness.
Unfinished required functionality is adoption implementation work, not a reason
to open another optimization study.

## Integrated execution sequence and final stopping rule

1. **Specify and admit the one design.** Recover consumer paths and authority,
   derive the estimator/controller and reuse rules, freeze physical predicates,
   workload roles and a finite algorithmic work budget, obtain complementary
   independent review, and add contract-derived guards/event tests. Missing
   authority blocks its dependent code, not unrelated preparation.
2. **Implement and verify the combined candidate.** Use focused numerical,
   derivative, conservation, rollback and chronology tests. Development profiling
   may direct corrections within this design. After two unsuccessful correction
   cycles or 60 active minutes, the orchestrator reassesses evidence internally;
   do not ask the owner to approve routine steps. No explicit owner wall/run cap
   was supplied. This allowance is not permission for repeated new designs.
3. **Freeze and run one final campaign.** Declare inputs, binary/source identity,
   reference refinements and same-host baseline/candidate measurement protocol
   before running. Include seven calibrated batches per required regime, each
   measuring complete chronological days, at least 100 ms calibration and 50 ms
   measurement CPU. Do not replay a fixed state and label it a day. Include the
   planned independent reproduction and controls; retain all failed runs.
4. **Verify and measure the adoption path.** After scientific checks pass,
   exercise authentic hillslope/watershed consumer runs and representative
   multi-OFE throughput/scaling/memory regardless of whether component cost
   targets passed. Prepare these workloads earlier. If an authentic path is
   unavailable, identify the exact integration work for adoption and mark its
   unperformed measurements NOT_MEASURED; do not substitute a synthetic PASS.
5. **Finish optimization and hand off for adoption.** Complete required checks
   and both reviews, retain source/evidence, and select the best scientifically
   valid implementation for adoption. Record improvements, regressions, remaining
   target misses and operational costs. A final cost miss changes that accounting,
   not the decision to move to adoption. Repair correctness or evidence defects
   within the selected design, preserving first failures; do not use repairs to
   renew optimization indefinitely. If an optimization regresses correctness or
   runtime, discard that change and retain the verified candidate. If required
   correctness remains unresolved, name the specific repair needed for adoption;
   do not reframe the outcome as another open-ended feasibility decision.

The final campaign allowance includes baseline/candidate pairs, independent
refinement/reproduction and a corrected rerun only when a named defect invalidated
the evidence. It does not authorize repeated retuning against final evaluation
cases. Any later optimization effort requires explicit owner reopening.

## Measurement boundaries and adoption handoff

Count setup, diagnostics actually required by the consumer, accepted and rejected
trials, event localization, retries and controller work. Report CPU and wall time,
startup/output scope, completed OFE-day denominator and all attempted-work counters.
Distinguish component cost from whole-OFE cost, fixed-support throughput from
chronological days, and synthetic runs from authentic application runs. Record
checksums/observability overhead separately when useful; do not subtract it to
claim a target pass or time a stripped kernel as an end-to-end run.

Practical completed-run cost is the primary optimization objective. Report regime
allocation misses and their contribution to representative workloads; do not
invent regime frequencies. Use attributable real workload mixtures when available,
otherwise report conditional mixtures/bounds. Account for ET and other owners
without double counting. The 48-support projection and isolated worst-case
transition allocation are diagnostics, not substitutes for measured whole-run
qualification. Keep all recorded targets as comparison benchmarks and report
actual attainment separately. Under the owner's clarified direction, missing a
runtime target does not veto adoption or trigger more optimization.

The adoption handoff must include:

- Scientific implementation and estimator/controller qualification.
- Completed-day cost by regime and authentic representative whole-run qualification.
- The chosen implementation and concrete default/cutover integration steps.
- Remaining correctness/integration repairs, supported domain and typed exclusions,
  and measured performance limitations to carry into adoption. Do not resume
  deferred ecohydrology.

The package completes the final optimization attempt and hands the verified
candidate forward for adoption; it does not issue a performance go/no-go verdict.
Scientific correctness remains required. No legacy fallback or silent removal of
native vegetation/snow-energy ownership is an acceptable adoption shortcut.

## Checks, independent review and custody

Execution selects and runs gates directly under testing-and-gate-strategy.md:
formatting, warnings-denied Clippy, focused/debug/release numerical contracts,
independent derivative/reference reconstruction, all touched A0/A1/A3 obligations,
forcing/event/rollback/restart tests, receipt conservation and consumer integration.
Run dependency audit if manifests/locks change. Production-critical changes need
immediate full correctness regression; campaign/release claims require exact-head
full-workspace correctness. External-authority fixture/binding edits trigger the
source anti-evasion and required-suite obligation checks. No TESTGATE/planner use.

Two distinct independent reviewers cover science/numerics/conservation and
QA/evidence/cost/custody, with same-reviewer fix verification. Their review must
cover actual final results and real-consumer claims; design advisers cannot
approve their own design. The scaffold does not claim those reviews have run.
Use repository role routing, at most two children and one mutable source writer.

Keep one maintained package.md. Retain source, inputs, binaries and raw evidence
under this package, not /tmp; record relevant source/input identities and any
required Nix pin before experiments. Enter tools/dev/develop and use the local
.venv Python. Release package-owned pins when final recovery obligations end.
Preserve unrelated work, remain on the existing branch, and keep commits local;
no push or deployment is included in this optimization execution.

## Scaffold verification and next action

Static: inspected predecessor results, adopted targets, relevant authority scope,
package/solver/kernel-preparation guidance and navigation. No numerical authority
was amended and no runtime code changed. Ran: package links, navigation uniqueness, authority-path existence, entry-commit
identity and `git diff --check` PASS. Rust checks, new scientific reviews and all
experiments are NOT RUN at scaffold time. Scaffold remains local and uncommitted.

Next action on an execution request: recover the real coupled consumer paths,
specify the single estimator/predictor/reuse/controller algorithm and prospective
workloads, then execute this record through its adoption handoff. Do not scaffold
another intermediate optimization package.

## Execution ledger

Execution started by the owner's “proceed with execution.” Parent owns canonical
amendment, integration, evidence and package disposition. Read-only extractor
/root/final_consumer_map is recovering real consumer paths and reusable coupled
workloads. /root/final_numerical_design is the named scientific adviser for the
missing prospective estimator/controller specification; that adviser cannot
satisfy independent acceptance review. At most two children, no nested spawning.
No numerical source changes or measurements yet. The first checkpoint specifies
one integrated design and freezes its scientific predicates before implementation.

### Recovered consumer and adoption seams (Static)

`crates/openwepp-runner/src/native_ground.rs::NativeGroundConsumer::consume_batch`
owns persistent state, provider/area identity, interval replay history and
chronological cursor, and calls
`crates/openwepp-hillslope-orchestrator/src/native_ground.rs::advance_native_ground_with_profile`.
That production V2 API remains explicitly snow-free/rain-free and rejects
positive snow and terminal packets. The current Radau candidate is detached.

The authentic hillslope path is
`crates/openwepp-runner/src/hillslope/05_runner_execution_and_outputs.rs` ->
`DirectProductionDayInputBuilder` -> `execute_direct_publication_stream`;
it does not call NativeGroundConsumer. Watershed supervision launches those
hillslope jobs through `crates/openwepp-runner/src/watershed_supervisor.rs`.
The existing real API campaign is
`crates/openwepp-runner/examples/native_ground_campaign.rs`, including chronological
7-day batches, traced/untraced equivalence, source identity and rollback.

Persistent snow currently enters the direct day frame through
`DirectSnowCouplingInputs` and compatibility snow carry, not the native ground
API. SC-LANDSURFACEENERGY revision3 still marks continuous-zero-snow coupling
as draft/unresolved. Prior thin-snow regime probes are diagnostic only and cannot
be relabeled current native consumer evidence. Required adoption work is a
persistent column/forcing handoff at the day builder/executor boundary with
exact-one snow/energy ownership and transactional chronology; unresolved snow
receiving-floor physics must be dispositioned explicitly. This does not reopen
the owner's adoption direction or authorize substitute process physics.

Scientific adviser recovered the estimator mismatch: the existing filtered
embedded defect has leading O(h^3), while the accepted third-order Radau method
has local O(h^4). A coarse h versus two h/2 comparison supplies a same-method
fine-error indication with the asymptotic 1/7 factor. This is a proposed numerical
method change, not yet canonical authority or a proved universal stiff bound.
Event crossing and donor admissibility require explicit prospective resolution.

### Prospective evidence reservation and scientific review

Recovered20immutable prior cells,3,360hourly records and14,646,328 fine steps;
source/raw/extracted hashes are bound in artifacts/inherited-reference-custody.json.
No physics was rerun and no missing historical statistics invented.
inputs/workload-manifest.json reserves all four full seven-day trajectories for
final evaluation, disjoint from development13fixed supports/analytic controls.
Candidate full-horizon evaluation has NOT RUN. Frozen ground is not snow cover.
inputs/cost-protocol.json prospectively declares paired full-trajectory workloads,
clock/output boundaries, calibrated seven-batch accounting and failed-run treatment.
Exact binaries will be bound after checks before final evaluation.

Primary and QA prospective reviews identified concrete incomplete specifications
for controller fields/ledgers, coarse gross, event commit/replay, vapor certification
and Newton refresh accounting. Fields/ledgers/refresh are clarified; phase replay
and tractable vapor-kink handling are being resolved with the scientific adviser.
No changed numerical implementation is admitted yet. The final optimization
must not grow into unrelated exact transcendental proof machinery.

Nix pin native-final-optimization-20261210 retains toolchain
8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49 until final
verification/custody; executor releases it at closure. Baseline-copy48testsPASS
in artifacts/baseline-tests.log. All current changes remain local/uncommitted.

### Selected numerical design and prospective science admission

SC-NATIVEGROUND v7 EXP005 selects one step-doubled Radau method using the
undivided coarse/fine difference for every controller observable. The initial /7
proposal is not implemented. All30controller observables/allocations are explicit:
12state fields,8gross phase,4directional vapor and6derivedsigned phase/vapor.
Energy/conserved/face operands remain closure diagnostics, not undefined LTE
fields. Daily/prefix indication ledgers, resets and rollback are specified.

The adviser identified a genuine gross-ledger inconsistency for long unsplit
phase crossings. The design uses earliest fine-event fresh replay to a narrow
outgoing-side bridge, strict phase closure, no state snap and no receipt
truncation. Only the named event-bridge gross/phase mismatch can refine;
conserved mass/energy, domain and nonfinite failures remain hard. Grouping uses
first-occurrence nontransitive windows, key+ordinal identities and exact fresh
replay membership/priority verification.

Continuous vapor threshold root certification was prospectively removed after
scientific review: the physical flux is continuous at deadband boundaries and
those kinks transfer no instantaneous state/source. Stage law/donor guards,
universal undivided error indication, exact closure and independent directional
receipt comparison remain. Observed modes invalidate caches but claim no continuous
root topology or exact event time. No custom transcendental interval library.

A0 and affected-unit proposal checks PASS. Primary /root/regime_correctness
independently verified all accepted fixes and returned prospective authority
admissionPASS: no remaining scientific blocker to contract-derived red tests and
detached implementation. This is not runtime/positive-snow/default/adoption
qualification. Complementary QA verification of concrete workload/cost custody
is pending; no changed numerical code has run.

### Implementation admission and reference mapping

Both independent prospective reviews PASS: /root/regime_correctness for numerical
authority and /root/radau_evidence_qa for evidence/QA. The latter independently
verified tools/validate_reference.py against retained records: all five profile
initial states match per case; candidate seed, geometry and soil inventories match;
3,360 source hourly pairs bind daily-local forcing to absolute chronology and
provider identity. Raw SI state and separate gross/directional receipt fields map
without conversion or netting to 336 observables per reference cell. Deliberate
seed, forcing, chronology and owner corruptions are rejected. See
artifacts/reference-normalization.json and reference-daily-observables.json.
No held-out candidate trajectory has run.

/root/final_solver_impl is executing the integrated SCv7 method in prototype/,
starting with contract-derived expected-red tests, then focused development
controls. Parent owns independent reconstruction/measurement harnesses. Hourly
state and incremental physical receipts are always materialized; optional fine
traces do not control scientific guards or counters. The baseline adapter uses
the actual unchanged NativeGroundConsumer.consume_batch, with matched release
profile and explicit differences in driver scope.

### Initial implementation review and execution correction

Primary reviewer /root/regime_correctness inspected the first controller slice.
Fine-only commit and coarse/fine observable construction were correct, but the
slice still needed typed retry versus hard-failure handling, attempted-work
preservation, per-day versus total limits, consecutive rejection reset, finite
quota/accumulator checks, forcing lineage prevalidation and distinct actual
matrix/solve counters. These findings are assigned to the same implementer before
acceptance. Known unfinished event replay/predictor/reuse were not misreported as
completed functionality.

The initial API expected-red test was compile-only, not behavioral evidence.
artifacts/trajectory-behavior-expected-red.log retains a subsequent runnable failure:
the inherited fixed-support admission cannot satisfy the new phase-bridge path.
That test used the first24intervals of the reserved freeze_thaw input and failed
before completion. This exposes a development overlap; the freeze_thaw full
seven-day case cannot be called wholly unseen. No seven-day candidate run or cost
measurement occurred. Parent directed replacement with existing development
fixtures/analytic controls and forbade further development against reserved
forcing slices. Final evidence must disclose this limitation; thresholds and
reference/forcing data remain unchanged, and failed evidence is retained.

Independent hourly closure checks reconstruct separate owner/phase/interface/
whole-system uncancelled operands and pass all20inherited cells; mass, energy,
interface and phase-energy poison controls fail as expected. This is inherited
checker validation, not candidate accuracy evidence. Cost QA identified and
assigned calibration-cap handling, exact pre/post freeze custody and actual
baseline projected-state/request equivalence before any paired timing claim.

### Reassessment and concrete reassignment

The first implementer repeatedly returned status without delivering the assigned
controller corrections. Parent reassigned a bounded source repair slice to
/root/final_controller_repairs (implementer role): trajectory/main/contract tests,
with taxonomy, attempted-work, per-day limits, finite guards, metadata and lineage
as the immediate deliverable. The former writer was told to stop these edits.
Event replay/predictor/reuse remain the subsequent integrated implementation work,
not an owner approval boundary or a reason to run an incomplete final candidate.

Baseline constructor descriptions (no simulations) and
artifacts/baseline-input-equivalence.json confirm exact conserved initial-state,
constitutive parameter and all168request equivalence for all four workloads.
Baseline release source additionally exposes soil phase partition. Rerun the
check against the final binary after any adapter change before freezing it.
Cost controls now reject insufficient calibration, incomplete denominators,
malformed work fields and nondeterministic output digests. No timed workload has
run. Canonical final freeze will bind code, inputs and binaries and be checked
before/after evaluation; production source cleanliness includes untracked files.

### Prospective independent execution harnesses

Parent-authored tools/evaluate.py compares complete traced/untraced outputs,
336daily/prefix observables per case, independent hourly closures, accepted-stage
physical laws/quadrature and fine-half conservation. tools/audit_controller.py
reconstructs all30undivided indicators and temporal allocation ledgers from
coarse/fine diagnostics. These candidate workflows are NOT RUN. Analytic
checks in check_stages.py and check_controller.py reject altered stages,
endpoints, receipts, indicators, budgets and prefix sums. The separate Python
physical reconstruction is reused with its historical source bindings, not
claimed as a newly created independent solver.

QA /root/radau_evidence_qa verified the prospective freeze/cost controls and
stage reconstruction controls. Final baseline binary/constructor equivalence and
both benchmark output digests remain explicit prerequisites to final timing.
The first24interval freeze_thaw exposure is carried into final evaluation
metadata; no claim that all four cases are wholly unseen is permitted.

### Repository authority checks

Ran the two applicable repository authority contract targets under the retained
Nix environment: 14testsPASS,0skipped (artifacts/authority-contract-tests.log).
No production Rust path has changed. Current canonical experimental admission
and unit checks also pass. These checks do not qualify the unfinished adaptive
candidate or imply positive-snow/default-path activation.

Same primary reviewer closed several initial controller findings and identified
remaining hard-arithmetic precedence, explicit coarse-domain admission, persistent
identity and complete field-mapping test gaps. They remain assigned to the current
implementer alongside the adaptive event slice; no final correctness PASS is claimed.

### Coarse scratch phase-closure clarification

The adviser identified that fresh localization aligns the fine event, not the
coarse event. Requiring private coarse gross phase closure at that same duration
can therefore prevent valid fine localization. Primary /root/regime_correctness
independently approved a prospective clarification: coarse conserved mass/energy,
finite/domain/donor checks remain hard; coarse gross phase residuals are retained
diagnostic estimation evidence, never netted/repaired/committed, and coarse gross
still enters all applicable undivided indicators. Every fine half and final bridge
retain strict phase/mass/energy closure, with only the already named fine bridge
phase mismatch eligible for bounded replay. Canonical EXP005 now states this
explicitly. No physical law or tolerance is changed. QA text verification pending.

A briefly attempted endpoint-net shortcut was rejected before any final run.
Parent detected that the initial claimed restoration had omitted dense guards;
the implementer then restored dense.rs byte-identically to predecessor SHA256
0d31a507d393e3523e7fe2936dde99de69db334760b549c8a191ce67e1d87216.
The forthcoming piecewise helper must preserve full gross reversals and interval
domain guards; successful compilation is not proof of restoration or physics.

### Bounded helper implementation and current remaining work

Controller bookkeeping unit tests now pass6/6 (controller-repair-tests.log),
covering hard invalid eta, nested attempted-work charging, metadata, daily reset,
rejection streak reset and prefix persistence. Coarse/fine event work is not yet
implemented. The first root helper passed simple point-polynomial tests but used
ordinary floating-point signs, so parent rejected its certification claim; it is
not evidence of interval-certified roots and must not drive final admission.
A fresh narrow implementer /root/certified_root_impl owns adaptive_dense.rs to
replace it with existing outward interval arithmetic, bounded signed brackets,
explicit uncertainty and actual-node tests. Other source writers are idle.

Both independent reviewers approve the coarse-phase scratch clarification.
Dependent implementation still needs piecewise gross variation, fine event replay,
predictor and bounded Jacobian/factor reuse, final adapter digests, frozen accuracy/
conservation/controller evidence, completed-day costs and terminal dual review.
No reserved seven-day candidate or timing run has occurred.

The replacement root helper now uses existing outward Poly/I arithmetic and
passes8focused tests (adaptive-root-certified-tests.log), including coefficient
uncertainty, tangency and exhausted-budget handling. Independent primary review
is in progress; it is not yet integrated into a candidate trajectory. A potential
constant-interval false-absence branch has been explicitly referred for review.

### Discontinuous conductivity reassessment (supersedes preliminary stop verdict)

Adviser and primary independently confirmed the exact scalar obstruction: for
y'=2 below0 and1 at/above0, y0=-1,h=8/15, all four coarse Radau branch patterns
are inconsistent while two fine halves end at0. Canonical soil conductivity has
a generic Tf jump (cold Ke=Sr, warm Ke=max(0,1+log10Sr)); the earlier claim of a
continuous constitutive transition was incorrect.

The initial recommendation to stop this candidate was challenged by parent:
EXP005 accepts finite residuals, not exact algebraic roots. At sufficiently small
bridges the jump residual can satisfy the unchanged /64tau and closure limits.
Primary /root/regime_correctness explicitly corrected its verdict: exact
nonexistence and O(h)/O(h) normalized-error behavior establish risks, not proof
of failure of the finite algorithm. No negative closure is claimed. Continue
already-admitted implementation only far enough for focused actual crossings,
residual/error/closure/work evidence and independent physical comparison. The
existing frozen full trajectories remain pending. No new bordered/one-sided/
saltation method or looser tolerance is authorized. Canonical wording now states
continuous state with potentially discontinuous RHS and requires those focused
checks. The paired cost protocol remains prospective and unchanged in scope;
no baseline-only substitution or fabricated speedup is permitted.

Ran tools/check_discontinuity.py (artifacts/discontinuity-diagnostic.json): exact
rational four-pattern counterexample, valid fine endpoint pair, and separately
constructed finite-residual coarse pairs. At H scale1e7J/m2, tau/64 allocation is
0.001562515625J/m2; a0.01J distance example has residual0.000666666667J/m2 and
therefore passes that finite residual test despite exact nonsolvability. This is
not a Newton or full trajectory run. Independent native one-sided cooling rates
are27.61678675/30.84588894W/m2 with conductivity0.6823636874/0.9030881660W/m/K.
These demonstrate the printed-law jump and why actual bounded crossing evidence
is necessary, not a universal method success/failure result. QA verified the
revised authority wording and evidence scope: PASS.

Root helper is independently admitted after fixes. Litter helper mathematical
controls pass but primary review found endpoint duplication, root-enclosure
variation bounds, stationary conversion, division and fixture-binding defects;
those are assigned before integration. Soil helper3testsPASS and primary review
is in progress. Continue these concrete in-scope corrections; no new method or
owner approval boundary is inferred from this internal reassessment.

Primary soil review found understated inverse uncertainty, a false cold Sr=.1
threshold, false dry-soil phase roots, unchecked threshold midpoint, uncharged
work, duplicate endpoint seams and self-comparing tests. These are assigned to
the same source writer. Litter re-review confirms previous gap/rounding fixes;
remaining exact positive-mass start-boundary handling and retained JSON test
binding are assigned. No helper admission is inferred from focused PASS alone.
This is a concrete in-scope correction checkpoint, not a new numerical design.

Prepared inputs/focused-crossings.json before candidate execution: native soil-Tf
warming and cooling controls,60s each, using fixed13 warming seed and independent
diagnostic cooling seed. Independent initial rates are+24.4888304/-30.8468672W/m2.
Prospective independent RK4 widths are0.2/0.1/0.05s; full spread U<=.2B and E+U<=B
retain the adopted protected limits. tools/crossing_reference.py is running these
references; these controls do not touch the reserved seven-day trajectories and
do not yet constitute candidate crossing evidence.

Focused independent reference execution completed: six runs (warming/cooling x
0.2/0.1/0.05s), all closures and sampled crossing directions PASS. Endpoint spread
is below4.1e-7K. artifacts/focused-crossing-reference.json binds raw evidence and
source identities. QA /root/radau_evidence_qa verified evaluator custody fixes
and six poison controls: PASS. Candidate crossing evaluator remains NOT RUN.
Current canonical A0/adopted units checks rerun PASS after discontinuity wording.

Primary /root/regime_correctness verifies litter exact-start/JSON fixes and admits
the helper, contingent on preserving interval uncertainty and charging work in
integration. Soil retains four concrete defects: approximate dry-Sr threshold
promoted to exact point; discarded inverse work; duplicate endpoint/coincident
threshold seams; recomputed rather than source-bound endpoint. The last writer's
completion wording overstated those items; they remain open.

Astra reassessment: continued correction has resolved actual independent-reference
and litter defects but the solver/controller is still unimplemented. Reassign
sole Rust writing to /root/adaptive_integration_impl for the bounded private
elementary solver (admitted predictor, modifiedNewton and cache semantics), while
keeping soil/helper source stable. /root/certified_root_impl is idle and must not
edit. This advances an independent required component without pretending the
soil helper is admitted. Queue its four corrections before physical integration.
No new method, tolerance or owner approval boundary is introduced.

Primary /root/regime_correctness and QA /root/radau_evidence_qa independently admit
the EXP005 gross-enclosure representation clarification: certify entire fine
phase closure, choose deterministic enclosed midpoint without repair, recheck
scalar closure, preserve exact zeros and outward half-sums, and use the upper
bound of the same abs(C-F) expression for admission and daily/prefix quotas.
Reference spread U is unchanged and excludes reconstruction uncertainty. Adviser
/root/final_numerical_design supplied this narrow interpretation and did not serve
as an acceptance reviewer. No new physics, estimator or tolerance is introduced.

At this earlier checkpoint tools/audit_controller.py was point-only. The resumed
execution has now repaired that evidence gap with outward upper-bound admission,
fine phase-enclosure checks and nonvacuous poison controls; independent
/root/enclosure_qa_resume accepted this preparatory scope. Actual candidate trace
integration and qualification remain pending; no scalar-only PASS qualifies them.

The first private elementarysolver slice reports3debug/3release and35library
tests PASS, logs adaptive-solver-debug-tests.log/adaptive-solver-release-tests.log.
Primary review found these tests insufficient: factor rebuilt every correction;
inherited factor not counted against two identities; refreshed branch signature
stale; cache published on failure; caller tokens not exact operand identities;
predictor multiplier selected per stage instead of pair; inaccurate pre-call
work counts. Supplemental findings: finite pore-invalid candidates must continue
canonical displacement scan, enabled invalid history cannot silently reset, and
a dimensionful64EPS inverse pivot rejects valid positive capacities. These remain
blocking until corrected and tested. No controller/full trajectory has executed.

Soil correction now binds source endpoint/deduplicates scalar partition points
and exposes a mutable work carrier, but H plus/minus one output ULP is not a
certificate for the derived dry-Sr/cap thresholds. Primary requires an actual
canonical predicate bracket or directed propagation, with no invented tolerance.
Actual root-bisection and inverse-call counts also remain to be verified; root
isolation call counts alone do not establish actual bisection accounting.

Reassigned sole Rust writing to /root/solver_correction_impl for a fresh bounded
rewrite of adaptive_solver.rs and its focused defect controls. Prior writer
/root/adaptive_integration_impl returned repeated partial/acknowledgement finals
and is now idle; those finals are not package completion. The rewrite is already
authorized repair within EXP005, not another method or new owner decision. Soil
threshold clarification is requested from the existing science adviser while
solver correction proceeds; no two source writers are active.

QA independently accepted the preparatory tools/enclosures.py arithmetic and
check_enclosures.py controls (whole-interval closure, midpoint false-pass poison,
upper-bound indication and malformed intervals). Resumed execution subsequently
wired it into the controller/stage auditors; actual candidate integration remains
pending. Final freeze inventory now
includes focused reference evidence and all its physical dependency identities,
including protocol JSON. Final freeze has not been created.

Primary /root/regime_correctness and QA /root/radau_evidence_qa independently
admit the canonical represented-predicate threshold recipe after adviser
clarification. Cap uses the actual logcap/ln(M) comparison; dry conductivity uses
actual Sr versus1e-7, preserving endpoint-side brackets and equality semantics.
At most96 iterations and temperature width<=1e-10K retain the existing precision;
further bounded refinement may serve root certification. Whole T/W caloric
interval evaluation plus represented endpoint H gives the threshold enclosure.
No residual tolerance, one-ULP certificate, approximate W==M shortcut or claim of
rigorous real-transcendental enclosure is authorized. Source/tag parity and every
probe/inverse attempt must be checked. Canonical text is updated prospectively;
helper implementation of this recipe remains pending after solver corrections.


Resumed preparatory evidence review after daemon restart: independent
`/root/enclosure_qa_resume` reports Static/Ran PASS for enclosures, stage and
controller analytic controls and diff whitespace. No blocking QA findings in
that scope. The nonzero uncertainty control has zero scalar difference but
positive eta/prefix totals, and all three bound-admission poisons fail. Entire
fine interval rectangle closure is independently checked with a lower bound on
the dimensional norm. This is not a candidate trajectory or qualification run.
The reviewer identified stale historical status wording above; it is reconciled.
Actual residual/tau trace binding was added afterward and has a targeted affected
review pending.

The same resumed QA reviewer verified the actual residual/tau evidence fix:
canonical /64 tau and actual residual admission are checked separately from a
cross-implementation residual reconciliation allowance (not a certified bound
for Python/Rust physical primitives). The new residual=tau/2 poison specifically
exercises reconciliation; residual=2*tau exercises nonlinear admission. Focused
stage/controller controls PASS. Existing metrics, 20 inherited hourly cells plus
four operand poisons, cost-protocol controls and enclosure controls also PASS;
none is a candidate chronological run or timing result. The final evaluator now
retains per-case audit failure status and continues the other declared pairs;
freeze/source verification remains outside that catch. Python compilation and
whitespace checks PASS; final evaluation has not executed.

Primary `/root/adaptive_primary_resume` found the expanded regime controls
vacuous: the writer had added exact starting-state bits to matrix identity, so
changed-state tests rebuilt regardless of selected stage signatures. Parent
independently rejected the same change because it disables intended cross-step
reuse. A subsequent initial-branch identity also over-invalidated the factor
assembled from the two actual stages. Required repair: exact geometry/forcing/h
and actual stage signatures own factor reuse; opaque caller regime tokens remain
diagnostic, not authority. Tests must independently demonstrate changed-stage-
regime invalidation and same-stage-regime changed-state reuse. The prior 16-test
PASS does not admit these defective cache/test changes. Existing valid component
results remain separate; no candidate run was made from this cut.

During integration preparation parent identified one new, specific defect in the
previously admitted litter helper; resumed primary independently confirmed it.
Capacity roots were built from pre-rounded scalar H_i-Lf*M_i nodes. Their
interpolating polynomial does not enclose all construction uncertainty of the
actual conserved H polynomial minus Lf times the mass polynomial. Required narrow
repair in integration: construct that outward combination from actual H/M nodes,
retain only canonical represented-source equality identities, and add a
near-cancellation control. Earlier helper review remains historical evidence;
current capacity-root certification is reopened on this concrete finding.

The resumed writer now reports18/18 focused solver controls in both debug and
release, including actual finite soil_saturation rejection/backoff with controlled
finite predictor history, exact cache lookup signature evidence, four-macro
lifetime and nonvacuous one-ULP geometry rebuild. The synthetic history is a
component control, not claimed chronological evidence. Accepted branch-change
work counters now include converged/inherited-factor transitions. Same primary
is verifying these fixes. Writer has moved to integrated physical admission and
chronological event replay within the same EXP005 method; no reserved days or
final timing have executed.

Independent primary `/root/adaptive_primary_resume` admits the current solver
component after inspecting source and both18/18 logs; reviewer separately ran
whitespace checks, not Cargo. This does not admit trajectory integration.
The previous writer repeatedly returned partial deliverables at the admission
boundary, so parent reassigned the bounded full admission implementation to
`/root/admission_impl` as sole Rust writer. No method or owner allowance changed.
Primary requires the repaired capacity constructor's constant genuine-inactive
and varying near-cancellation controls; source endpoint equalities alone cannot
prove a varying-mass polynomial identically zero.

Parent added a fine-event journal auditor and nine analytic custody poison
controls (`tools/audit_events.py`, `check_events.py`,
`artifacts/event-audit-controls.log`). It checks keys, direction, fine-root
membership, final first-occurrence window, phase priority and ordinals, explicitly
not continuous root certification. Both evaluators now require this evidence;
the focused crossing must contain an actual committed soil0/Tf occurrence with
its prescribed direction. Independent preparatory QA is pending. No evaluator
has run against the new candidate.

Current A0 contract admission and affected SC unit compliance rerun PASS against
base03f75e3f0, after the gross-enclosure/represented-threshold clarifications:
`artifacts/authority-current-a0.log`, `authority-current-units.log`.


Same resumed QA verified the event replay/ordinal fixes: selected pre-replay
membership/priority and immutable conserved source bind to fresh coarse/fine
trace sources; ordinals derive from ordered nonoverlapping root enclosures,
with ambiguous repeats requiring refinement. The true transitive-chain and
relabeled same-key ordering poisons fail. Event/stage/controller controls and
whitespace checks PASS; this is preparatory evidence, not a candidate run.

Actual elementary-to-admission integration now runs: warm_1800 h10 and
frozen_1800 h60 must return Fine Admitted, and one-ULP geometry and h mismatches
are hard. Debug/release five focused admission tests passed in
`artifacts/admission-integration-{debug,release}.log`; after strengthening the
crossing test to require actual Coarse Admitted and adding the h mismatch,
current debug5/5 also passes. No chronological crossing is qualified by these
component tests. The prior coarse-error/default-diagnostic test loophole was
identified by parent and removed.

Phase closure exposes an explicit role and records all eight scalar and interval
diagnostics; finite coarse phase discrepancies are diagnostic, fine mismatches
reject, and hard nonfinite errors retain their classification. All nonzero
litter/soil helper work must survive every later exit. A literal single-carrier
refactor is not an acceptance requirement where pre-helper work is actually
zero; parent narrowed correction to demonstrated dropped-work paths rather than
imposing redundant architecture. Correlated litter thermal polynomial guards
are implemented. Current writer is completing soil dense-pore/thermal and stage
own-phase guards; independent whole-system closure and actual-path threshold/
source-endpoint helper changes remain next.

The admission writer's next cut passes6/6 focused tests in debug/release,
including actual warm/frozen admission and coarse litter-crossing admission,
plus pore/partition/absent-liquid-withdrawal stage poisons. Correlated litter
thermal and soil W/Sr hull guards are implemented. Current in-scope correction:
new canonical forward probes must be counted, inverse/forward errors must retain
typed causes, structural zero-water soil must not acquire artificial interval
width, and uncertified mass/cap/H ranges must be Unresolved rather than falsely
called physical violations. Independent whole-system closure remains pending.
The domain source/tests are not independently admitted yet.

Fresh bounded writer `/root/admission_completion` completed four-margin
classification, uncancelled independent system mass/energy closure and canonical
stage partition norms; focused debug/release admission tests8/8 PASS in
`artifacts/admission-completion-{debug,release}.log`. Primary's stable review
accepts these seams but retains three defects: actual stage violations currently
map to retryable Unresolved, finite uncertified soil H ranges map to HardDomain,
and fine phase rejection loses its computed diagnostics. Those precise fixes and
nonvacuous end-to-end controls remain required before admission acceptance.

Parent identified why the attempted on-path threshold helper failed its linear
Tf endpoint fixture: coefficient construction encloses c2 around zero, and the
historical range rule returns unresolved before using a strictly signed
whole-interval derivative. Parent proposed the exact sufficient proof
D=c1+c2*[0,2]; a strictly signed outward D proves monotonicity and endpoint bounds.
Primary confirmed the mathematics but required a prospective authority change
because EXP-004 explicitly disallows this case. Parent added the narrow EXP-005
paragraph, leaving EXP-003/004 unchanged; an adaptive-only range method is planned.
Both independent reviewers now statically ACCEPT the exact amended text:
`/root/adaptive_primary_resume` verifies the all-coefficient monotonicity proof,
zero-containing-D original rules, no epsilon and unchanged historical algorithm;
`/root/enclosure_qa_resume` verifies scope, controls and contract-first sequencing.
No derivative-hull implementation existed at review. This record admits the
amendment before dependent contract tests/implementation. Current A0 and affected
unit checks pass after this text change. No final workload has executed.

Resumed execution: primary verified the admission range/error classification and
phase-payload implementation. The all-diagnostics comparison gap was corrected
with interval endpoint-bit and closure-array equality assertions; verification
is pending the next stable helper cut. The first derivative-hull implementation
was written before its direct contract controls despite the assigned sequence.
This is a sequencing deviation: subsequent controls or disabled-proof negatives
will be labeled retrospective, not preimplementation expected-red evidence.
The canonical amendment itself was independently admitted before implementation.

The on-path soil threshold cut passes68/68 full library tests in debug/release,
but dedicated derivative controls and removal of unused fabricated source-water
fixture fields remain required. No actual adaptive trajectory has run.

Parent added tools/check_fixed_regression.py for13 historical fixed supports.
QA /root/enclosure_qa_resume identified removable Python asserts and missing
per-case historical input-hash binding; both were repaired and the same reviewer
verified them. Compilation and whitespace checks pass; regression execution is
NOT RUN pending stable source/binary. This harness allows only added stage
selected-regime metadata, requires exact other outputs and runs the inherited
independent physical audit. It does not claim adaptive accuracy.

Integrated-driver implementation is now owned by /root/trajectory_completion.
The first transitional route compiled and reached actual elementary/admission
execution, but the phase-crossing contract failed at minimum support after48
rejections and0.6791353225708008 s attempted progress, with no event localization.
The failure is retained in artifacts/trajectory-adaptive-first-failure.log.
The transitional SupportOutput adapter discarded necessary interval/root/work
information; parent explicitly rejected it as a final integration architecture.
The writer is replacing it with real elementary/admission payloads and completing
event replay. No completion, chronological accuracy or cost claim follows.

Primary accepted the range proof and path-bounded helper except for derived
arithmetic overflow being conflated with ambiguity. A typed adaptive range seam
and finite-coefficient overflow controls are implemented; focused control passes,
with independent verification and successful path-work-count control pending.

QA /root/enclosure_qa_resume verified final-freeze regression custody fixes:
new regression raw and binary digests bind the PASS summary, source identities
resolve relative to repository root where possible, and freeze checks their
current bytes. Historical fixed13 execution itself remains NOT RUN.

Integration reassessment: broad driver assignments repeatedly returned partial
scaffolds. Parent retained source and split correction into concrete accounting,
scratch-proposal, root-coordinate and localization increments; this is an internal
execution correction, not a new package or owner stop. Accounting now records25
actual counters and preserves rejected elementary/admission payloads. Nine focused
debug/release tests pass (trajectory-accounting logs); the three new counter
controls are synthetic ledger checks, not actual rejected-support workflow proof.
The prospective cost schema includes the25 counters; synthetic cost controls PASS.

Scratch C+2F execution and a preliminary localizer compile. Parent identified
missing fine-B time translation, incorrect comparison of old/new root times,
invalid pre/post bracket updates, and potential acceptance of boundary-rejected
fine legs. These are being repaired before integration; no event/crossing result
is accepted. Root translation/grouping controls and the completed replay loop
remain required.

Primary verifies the typed range-result fix, but requires stable typed NonFinite
cause preservation through admission/trajectory rather than HardDomain or Debug
text alone. Durable overflow-test evidence and successful on-path work-count
control remain pending. No reserved final workload or benchmark has run.

Parent completed the actual trajectory integration join: real gross intervals and
upper-bound indications, actual fine/coarse stages/residuals/tau/phase diagnostics,
fresh replay journal and immutable-source witness, scratch cache publication and
full attempted counters. The integrated litter-crossing test still FAILS at
0.6791353225708008 s after23 event replays; retained
artifacts/trajectory-replay-development.log and profile-only diagnostic logs.
No completed trajectory or performance qualification follows. Predictor history
and remaining cache optimization/verification are still pending.

Two concrete causes were isolated. The litter margin path still called the
historical nonnegative certificate despite the adopted adaptive range proof;
writer /root/admission_completion is correcting that precise call site and typed
NonFinite propagation. Separately, the first fresh scalar-phase-mismatched replay
ends at0.6887812167406084 s while its certified outgoing root lies at
0.6791251842869884..0.6791258411599447 s. Requiring the event already to lie in
the final1us before using this post-side localization evidence is circular.

Parent prospectively amended SC EXP005: otherwise hard-valid fresh scratch whose
sole fine defect is the named scalar phase mismatch may supply certified post
upper-bracket evidence before final narrowing. It cannot establish pre-side,
satisfy eta, commit or publish; interval-only uncertainty supplies no observation.
Every final fresh1us replay still passes all original guards and the same shared
64 limits. Primary /root/adaptive_primary_resume and QA /root/enclosure_qa_resume
both ACCEPT the exact text before dependent tests or implementation. A0 and SC
unit checks PASS current text. Code still rejects this broad scratch at this
checkpoint; expected-red exception/no-leakage controls precede the code change.

After the margin call-site and broad-post repairs, actual litter crossing still
FAILS at0.6791563428123482 s (50 accepted macro supports,48 rejected,269 replays):
artifacts/trajectory-replay-margin-repair.log. Site diagnostics identify finite
nearly-constant soil H range ambiguity at tiny support, followed by an all-support
litter root enclosure whose adjacent open gaps have zero width. These are concrete
certificate/partition defects, not relaxed physical-error requirements.

Parent prospectively specified a general outward Horner P([0,1]) full-range
certificate for EXP005 when sharper proofs are unavailable, with strict-sign
root absence only, unchanged zero-containing root-isolation rules, hard nonfinite
and separate actual-value negative witnesses. Historical fixed path is unchanged.
The litter-only zero-width open-gap rule retains every separately accumulated
root-enclosure variation and root identity; strict overlap remains unresolved
and soil is explicitly excluded. Primary /root/adaptive_primary_resume and QA
/root/enclosure_qa_resume ACCEPT the exact canonical amendments before dependent
controls/code. QA separately confirms: a zero-containing full H range remains a
valid enclosure; only root-absence or a straddling nonnegative-domain certificate
is unresolved without further evidence. Expected-red tests precede implementation.

Primary also verified the structured admission-helper cause fix. General range
implementation, zero-gap repair, remaining trajectory optimization/integration
checks, actual60s references, final frozen campaign and costs remain pending.

Parent completed the missing actual outward theta-width check and litter-only
original-time touching-gap partition.85 library controls and the actual1800s
litter crossing PASS (root-precision-partition-debug-fixed.log and
trajectory-root-precision-repair.log). New precision/partition controls initially
failed compilation because the helper did not yet exist; this is not claimed as
behavioral expected-red evidence. All prior authentic failures remain retained.
QA reviews the same fixes. Primary outer integration review accepts transactional
fine-only receipts and certified indication uppers, but identifies missing daily
physical receipts, representable-advance prevalidation and original occurrence
identity in replay evidence. Those integration corrections remain in scope.

Root precision/partition release controls PASS85/85. QA verifies the actual
precision proof and original-time touching fix; its remaining request is an
integrated touching-partition control rather than helper-only coverage. Sole
Rust writer /root/trajectory_final_fixes owns that control and the four accepted
outer integration findings. Parent added independent daily physical-receipt
reconstruction and five poison controls, allPASS, awaiting QA review.

Primary reviewed the remaining history/cache join: use disposable coarsecache
and transactional finecache, expose already computed initial_zdot, retain prior
committed macro history through rejection, feed admitted fineA start derivative
to scratch fineB history, and reset history only at canonical startup/forcing/
event points. Initial state forward evaluation must be charged once to both
cumulative and first-day stage counters. No additional scientific authority or
physical stage evaluation is needed. This join remains pending implementation.

QA /root/enclosure_qa_resume verifies the strengthened Python audits: daily
physical receipts now use48 ordered fine operands/day across24 macros, distinct
non-associative energy operands, exact reset and seven poisons including reorder
and overflow. Original event selection witnesses now bind per-key/direction
ordinal and original enclosure to proposal bounds and fresh occurrence rank;
16 event poisons PASS. QA reran controls and git diff --check, no findings. These
are preparatory independent audits, not candidate trajectory qualification.

Outer integration writer reports87 library and3 trajectory controls PASS with
reserved7day test ignored. Its attempted86401s development forcing extension
FAILS at9987.07327078583s with61 accepted/53 rejected supports and0events.
The physical day test was replaced by a deterministic ledger seam, not relabeled
physicalPASS. Writer's trajectory-86401s-development-failure.log is a reconstructed
command/failure excerpt, not complete raw capture. Parent materialized the exact
standalone trajectory input in artifacts/development-day-boundary.json from the
pinned predecessor cases[0]; fresh raw reproduction/diagnostics remain pending.
Current repository authority targets PASS16/16 after the latest canonical changes
(artifacts/authority-current-contract-tests.log).

Parent repaired the actual nearly-constant warm-soil gross rejection using the
full-range strict H>H(Tf) proof of canonical W=M and structural-zero phase.
Primary confirms existing authority; QA independently accepts. Authentic
expected-red captured-node control precedes repair;89 library controls PASS.
No equality/crossing/cold path is bypassed; actual canonical probe remains counted.
The direct extracted production litter partition seam also passes QA, retaining
both touching identities/variations and rejecting a one-ULP time overlap.

The86401s development extension still fails, now conclusively at receiverless
litter capacity: profile z0.M=2.3999999996007313 versus B_l=2.4kg/m2 at
9987.07326858558s. Humidity0.009 continues condensation under prolonged original
1800s warm forcing. Raw development-day-cap-output.json/stderr.log and standalone
development-day-boundary.json retain reproduction. No drainage/receiver physics
or capacity normalization is introduced. Primary assesses required typed physical
classification; this extension is not reported as completed-day evidence.

Primary verified all four outer integration fixes. Writer trajectory_final_fixes
now owns the accepted-history/fine-cache join and initial-stage work accounting.
Parent completed benchmark adapter aggregate work and full last-output FNV-1a64
repeatability digests after both clocks (not cryptographic custody); these adapters
await build/review and actual measurement. Runtime failures retain typed payloads
and attempted work with no completed-day denominator.

Parent completed history/fine-cache integration after another partial worker
return: accepted start derivative is retained across rejection, forcing/event
resets apply, fineB uses admitted root-free A history and actual half duration,
coarse factors are disposable, final fine factor ages once, and the standalone
initial forward evaluation is charged to cumulative/day counters with typed
failure preservation. Actual cache-reuse and initial-failure controls PASS.
Primary accepts these seams statically; stronger production reset traces remain
desirable. Baseline digest adapter tests PASS2/2. QA verified corrected cost
failure-schema validation and five poisons, without any benchmark claim.

First actual two60s soil-crossing evaluation FAILS for both directions, retained
in artifacts/focused-crossings-development-1. Parent's difference-based adaptive
quadratic construction and exact correlated cold-H endpoint subtraction preserve
the legacy constructor, complete vertex/threshold partition and physical bounds.
Two authentic expected-red controls precede changes;94 library tests PASS. QA
independently accepts the precision/guard behavior.

Warming diagnostics show event-bracket midpoint stagnation near0.790194s, with
an admitted post-root still~10ms before its endpoint. Parent prospectively amended
SC EXP005 to allow only this bounded representational-stagnation proposal reject/
halve response, retaining every hard/64/min/admission bound and committed history.
Primary and QA accepted exact text before controls/code. Authentic expected-red
precedes helper repair. Primary then caught pre-existing ambiguous group/Unknown
paths sharing outerRetry; parent separates StagnationRetry from ordinary nonlinear
NumericalRetry and makes unresolved membership/side typed EventIdentityUnresolved.

Second60s evaluation stillFAILS (focused-crossings-development-2): warming at
0.7902053457985561s, cooling at0.6411266326904297s. No reference/trajectoryPASS
is claimed. New profile evidence isolates cold capped-water enclosure widening
and1e-10K inverse uncertainty dominating gross indicators at microsecond supports.
Narrow canonical inverse precision/capped-plateau proof repair is under review.

Primary corrected its initial capacity classification claim after inspecting raw
logs: the86401s extension has no certified B-M crossing and its numerical minimum
failure must not be relabeled NG-E003 from proximity. A separate missing required
general StorageCapacity fine-event/typed receiverless route remains to implement;
it needs fresh immutable-start re-observation and<=1us localization plus valid
pre-side/allremainingguards, without an invalid post-capacity state or LTE commit.

Continuation: canonical adaptive inverse refinement to1e-13K retains the96
bisection/residual bounds and preserves historical1e-10K behavior. Certified cap
classification at both inverse extremes yields exact W=M only on that proved
plateau. Two authentic expected-red controls precede implementation;98 library
controls PASS (adaptive-inverse-debug.log). QA `/root/enclosure_qa_resume`
accepts these changes with no findings. Actual focused-crossings-development-3
still FAILS: warming commits0.79010009765625s, cooling commits0s, both typed
fresh_membership_or_side failure. No failed result is relabeled PASS. New cooling
profile shows admission uncertainty rather than a successful crossing certificate.
The next supported in-scope correction examines polynomial segment direction
using the already complete vertex partition, without tolerance changes.

Parent baseline preparation: release rebuild PASS, exact constructor equivalence
PASS for all4 cases ×168requests (baseline-final-build.log and
baseline-final-input-equivalence.log). No simulation/timing inferred. All8 Python
control suites PASS in continuation-check_*.log, covering controller, cost,
discontinuity diagnostics, enclosures, events, hourly reconstruction, metrics and
stage audits. New actual benchmark adapter control is prepared but NOT RUN.
Baseline binary retained in artifacts/native-ground-baseline; its build target is
/workdir/.cache/openwepp/native-final-baseline-20261210. Package owns retention
until final measurement/custody completes; source remains reconstructible in
prototype/baseline with its Cargo.lock and pinned package environment.

Primary static review confirms existing authority permits certified polynomial
piece direction to refine the outward water-displacement sign after complete
vertex partition. Strict global derivative or strict curvature/interior vertex
proof is required; ambiguity retains Uncertain. Writer reports12 soil tests PASS,
but actual focused runs still encounter later unresolved admission/event evidence.
The writer continues that concrete in-scope diagnosis; no new scientific method
or tolerance relaxation is authorized by this reassessment.

Execution reassessment: prior writer again returned incomplete controls and
unbound prose summaries instead of raw run capture. Parent and QA identified the
same vertex-correlation implementation omission; source was corrected, but the
claimed new controls remained absent. The two files
focused-cooling-vertex-profile.log and focused-warming-vertex-rerun.log are writer
summaries, NOT primary raw evidence. Do not use them to quantify an accepted
blocker or claim current qualification. New writer `/root/final_crossing_repair`
owns actual new controls, a fresh source-bound development-4 evaluation and raw
diagnostic capture. Primary reviews the resulting specific blocker/correction.
QA accepted benchmark-control structure with two fixes: bind seed artifact and
require positive wall time; parent applied both, actual execution remains pending.

Source/dependency checks: baseline adapter rustfmt and warnings-denied Clippy
PASS (baseline-final-clippy.log), formatted release rebuild and exact four-case
constructor equivalence PASS. Baseline cargo-deny first found3 unversioned path
dependencies; parent added exact=0.1.0 constraints matching local crates.
Recheck baseline-dependency-fixed-bounds.log has bans/licenses/sources PASS,
advisories FAIL for inherited chrono RUSTSEC-2026-0543, thrift RUSTSEC-2026-0435
and unsafe-libyaml RUSTSEC-2024-0449. Production dependency comparison reproduces
all3 plus other existing findings (production-dependency-advisory-comparison.log).
Production manifests/locks remain unchanged; this is recorded existing dependency
debt, not a waived check or solver failure. Isolated candidate cargo-deny PASS
for advisories/bans/licenses/sources (candidate-dependency-check.log).

Fresh source-bound evidence now supersedes the prior writer summaries:
artifacts/focused-crossings-development-4 and focused-crossings-profile-raw
retain complete inputs/stdout/stderr/source identities.99 library controls PASS,
including the actual cold-node triple and vertex orientation/ambiguity control.
Both actual60s controls stillFAIL. Primary's raw review separates two causes:
(1) fixed1us soil-root isolation yields [0,h] on a7.408439417488921e-9s support,
so the root overlaps both partition endpoints and causes Unresolved;
(2) after halving, at h3.7042197087444606e-9s signed-phase field26 upper
3.215205879314455e-13kg exceeds daily quota3.429833063652278e-14 by9.3742;
at h1.852109798861079e-9s field7 liquid scalar C/F difference
6.039613253960852e-14kg exceeds quota1.7149165318261398e-15 by35.2181.
The latter is an actual represented scalar difference, not solely enclosure width.

Primary recommends one bounded existing-authority repair: refine soil-root
brackets below actual support scale within the same64bisections, preserving exact
endpoint equality/rearm and never merging/dropping roots by epsilon. This may
admit the event-containing support before the allocation collapses. Parent assigns
that correction and short-interior/exact-endpoint controls to final_crossing_repair.
If the fresh valid bridge still fails eta, disposition EXP005 unqualified under
its current allocation; do not pursue further inverse tightening, quota floors,
projection or estimator/acceptance changes. Preserve the fixed-support verified
implementation as the adoption reference. This is a final evidence-directed
correction, not renewal of an optimization campaign.

Final bounded soil-root correction materially progresses the actual workflow:
focused-crossings-development-5 contains two complete60s candidate outputs.
100 library controls PASS. Protected independent physical comparisons pass before
later audits fail: maximum(E+U)/B warming2.4460169356643746e-5 (litter temperature,
E1.5021582271401712e-6K,U9.438587085242034e-7K,B0.1K), cooling
4.093409984307073e-6 (soil0 temperature,E8.317499577970011e-9K,
U4.0102349885273725e-7K,B0.1K). Warming46accepted/24rejected, cooling42/31.
The evaluator stillFAILS: warming outward indication enclosure soil0.temperature_k;
cooling independently reconstructed solver residual. Primary is checking whether
these are producer defects or audit reconstruction using approximate inverses at
selected-side discontinuities. No accuracy/closure tolerance is changed.

Parent actual benchmark-adapter control PASS (ten-second n1/n2 aggregate/digest,
initial-failure rollback/work), fixed13 exact historical regression PASS and44
independent values/smooth derivatives PASS on releaseSHA
a2551fcd6e919ce32832cee5b576636df37e93f953424aa31a9f23c75c6d1a6b.
Complementary selected-side Rust controls remain covered by full prototype tests.
Terminal authority16testsPASS after retrying an infrastructure-only Cargo target
ownership collision with taskid final-authority; first failed dispatch retained.
Source-quality cleanup is now assigned separately; structural diagnostics receive
explicit scoped treatment, not an inherited-lint waiver for newlyauthored code.

Final freeze preparation: actual point-operand trace and selected-stage Python
rate reconstruction resolve the two audit defects without changing tolerances.
Derived fine gross sums preserve the outward -minsubnormal lower endpoint, while
all coarse/half physical sources retain nonnegative guards. New poisons PASS;
primary and QA independently verify fixes. Focuseddevelopment7 bothPASS.
QA's low nonblocking gap remains: the ambiguity test checks helper overlap rather
than a full analyse_soil_gross Uncertain integration poison; source guard was
reviewed as fail-closed, with actualcold/reversal controls executed.

Exact final release regression artifacts: fixed-regression/, physical-regression-final/,
benchmark-adapter-final/. Earlier source-bound runs remain under their original
names (fixed-regression-before-trace for the prior candidate). Finalfreeze115files
PASS. Reserved evaluation launched with tools/evaluate.py; complete raw outputs go
to artifacts/heldout/, summary heldout-evaluation.json. Parent owns remaining
measurement and evidence review. No more numerical edits are planned.

### Terminal independent reviews and selection

Primary `/root/adaptive_primary_resume` reviewed final source and frozen raw
science/cost evidence (Static; targeted read-only diagnostic reconstruction Ran,
not a duplicate campaign). Accepts limited snow-free/rain-free scientific result:
all4cases7days, traced/untraced agreement, all auditsPASS. MaximumU/B0.001706,
worst hourly closure ratio0.073203, fine closure0.046798, stage reconstruction
<0.00781. Freeze–thaw28events are caloric thresholds only, not storage capacity.
High remaining domain gaps: certified receiverless B-M/NG-E003 route, positive
snow and authentic hillslope/watershed integration. Reviewer supports retaining
the prior implementation because the adaptive candidate regresses runtime;
no default/release approval is inferred.

QA `/root/enclosure_qa_resume` independently verified all8raw traced/untraced
hash bindings, freeze115files, final regressions and cost custody.67 raw cost
entries =56measurement +11calibration, seven measurements/method/case,
>=50msmeasurementCPU and>=100mscalibrationCPU, deterministic digest/work and
complete seven-day denominators. QA accepts evidence and selection, with these
explicit caveats: freeze–thaw's first24hourly intervals were development-exposed
(the seven-day continuation was reserved); the other3cases had no chronological
development exposure. Baseline dependency advisoryFAIL remains outstanding.
Do not describe all4cases as wholly unseen or snow-covered.

Local source/evidence commit is next, followed by exact-commit repository
format/lint/full-workspace/doctest checks. These broader requirements do not
change the final scientific protocol or reopen optimization. Known unrelated
production dependency advisories remain unresolved rather than silently waived.

Terminal diff reconciliation: production crates/root manifest/lock unchanged;
changes are SCv7 experimental authority/navigation and the isolated package.
Staged whitespace inspection reports retained raw log formatting and a trailing
blank line in frozen prototype/kernel/Cargo.toml and tools/normalize.py. These
are nonbehavioral retained-byte findings, not Rustfmt failures; frozen source/raw
evidence is deliberately not rewritten after measurement to silence them.
All scoped Rust format/strictlint requirements pass. Full repository checks will
retain their own results without claiming baseline dependency failures are fixed.

### Final repository validation and retained-source handoff

Ran against exact clean commit dd42b1a519809fb78d82d2dc608364b8ea375b69,
with HEAD and clean status unchanged at completion (workspace-closure/summary.json):
workspace rustfmtPASS, warnings-denied ClippyPASS, canonical full-profile nextest
2580/2580PASS (3slow;38existing filtered/ignored exclusions), workspace doctest
command successful with0defined doctests, executable-placeholder scanPASS.
Full JUnit/raw logs are retained in artifacts/workspace-closure/. No production
files/manifests/locks changed. Repository cargo-deny advisoriesFAIL on inherited
production dependencies, while bans/licenses/sourcesPASS; isolated candidate
dependency auditPASS. This outstanding gate prevents an unconditional broader
campaign/release-closure claim; no exception or silent waiver was introduced.

Adoption-scope correction, independently verified by primary: the high storage
capacity finding above applies only to the discarded EXP005 prototype. Retained
production native_ground.rs already maps CapacityLimited to LitterCapacity,
detects B-M crossings, localizes with phase-before-capacity priority and returns
NG-E003 when receiverless. Interval publication and runner batch rollback are
transactional. The existing native_ground::tests::negative_matrix_capacity_without_receiver_is_atomic
PASS is present in current full-junit.xml (exact-capacity condensation/rollback;
not a distinct from-below competing-event qualification). Do not carry a missing
capacity implementation task into adoption of that retained V2 consumer. Native
positive-snow/default-path integration and authentic application cost remain
separate unperformed obligations.

Final scientific selection and evidence were independently accepted by
/root/adaptive_primary_resume and /root/enclosure_qa_resume; no new optimization
is authorized or proposed. The follow-up evidence-only commit records these
checks/corrected handoff; it changes no frozen source, authority or measurement.
Source/binaries/raw evidence are local Git-preserved; no remote publication was
performed. Package executor retains the Nix pin native-final-optimization-20261210
(toolchain8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49,
confirmed present) for frozen-experiment recovery until adoption/archive custody
explicitly releases that recovery obligation. Frozen binaries live in artifacts/;
rebuild caches remain /workdir/.cache/openwepp/native-final-optimization-20261210,
native-final-baseline-20261210 and targets/final-authority. External reference
custody retains its previously recorded owners/paths; no cache/source was deleted.
