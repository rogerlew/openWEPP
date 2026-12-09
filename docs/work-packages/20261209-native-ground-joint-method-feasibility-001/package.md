# Native ground joint numerical-method feasibility

## Objective and authorization

Owner's 2026-12-09 "proceed" adopts the proposed joint numerical-method
feasibility package: select and contract one temporal/cold-inverse candidate,
implement an isolated prototype, run the same four cases, and make a measured
go/no-go decision. Entry: clean main d4eabefafbb50f2bc260863788dd01aec2d7ef3a in
/workdir/openWEPP-ecohydrology-reset. Local scoped commit authorized; no push or
branch/worktree change. This package is implementation plus synthetic diagnostic
validation, not empirical calibration. No full ET/snow expansion or default
activation. A successful feasibility result triggers a separately reviewable
production-replacement increment with superseded-path deletion and full gates;
a negative experiment may complete this study without qualifying deployment.

Whole representative OFE budget remains500usCPU/550uswall per day, with native
ET250usCPU included. The generous ground remainder is250usCPU; other OFE work
still needs a share. Frozen750us, mixed1500us, transition2500usCPU are whole-OFE
ceilings, not ground allocations. Ten-OFE-century182.625CPU s/210wall s;
scaling12 and2.2; RSS128MiB+16MiB/OFE. Prior measured ground-only costs are
4387/7955/55062/62731usCPU/day (dry/wet/frozen/transition), excluding ET/otherOFE.
Predecessor diagnostic evidence shows LTE rejections48–49%,5.75–6.62elementary
calls per accepted proposal, and cold inverse samples~1.6us versus warm6.6ns.
Numerical sensitivity passed; deployment failed. Do not relax these budgets or
the adopted physical accuracy/closure/event requirements.

## Scope and method checkpoint

Read SC-NATIVEGROUND-001 v2 printed equations, calorics, support/event/controller,
guards and output authority; it is complete bounded science authority. Select
one replacement candidate before implementation with explicit equations,
residuals, evaluation budget, adaptive response and typed terminal failure.
`/root/joint_method_science` advises the named open decision of a feasible
integration/inverse pair and cannot accept its own design. Parent records the
choice and runtime allocation before delegating implementation. The candidate
must integrate the same physical fluxes, not substitute surrogate physics.

Before code, amend canonical authority with a clearly isolated experimental
method specification that leaves the approved production v2 path unambiguous.
Use contract-derived expected-red checks before candidate implementation.
Prototype source/harness/inputs/results live in this package, disconnected from
the production workspace. Existing production core/runner remain unchanged
through the feasibility decision. Baseline and candidate are selected only by
separate diagnostic executables/commands, never runtime failure dispatch.

Production inventory: real NativeGroundConsumer -> advance_native_ground_with_profile
-> v2 coarse/two-fine Euler plus canonical bisection; exactly one current default-off
production solver. Candidate prototype is unreachable from production. At a
later positive cutover, replace inverse/integrator in the canonical core, delete
the superseded implementation/tests/selectors, keep history as rollback, and
prove real consumer use. Do not add a production fallback/eligibility chain.

## Acceptance and execution

Freeze candidate scientific protocol, accuracy predicates, inputs and executable
before result-bearing runs. Reuse the exact four seven-day bare-ground forcings
and existing refined references from20261208-native-coupled-consumer-admission-001.
Preserve adopted budgets:0.1kg/m2 phase stores,0.1K temperatures,1kg/m2 daily
vapor/gross phase totals; reference spread<=20% budget and discrepancy+spread<=budget.
Recover the complete protected-output inventory before freeze rather than
reinterpreting this abbreviated list. Retain independent flux/phase/closure
reconstruction, typed invalid-state/support/failure/atomic rollback tests,
event topology/timing policy and full interval completion. Exact continuous
identity to the prior numerical method is not an acceptance criterion.

One planned authentic four-case correctness run plus repeated practical timing
and the prospective reference comparisons are allowed. Focused method tests
precede this run. Preserve first failures; in-scope implementation defects get
bounded correction and affected re-verification, not permission loops. No
post-result tolerance/forcing/method sweep to obtain a pass. Two unsuccessful
cycles or60active minutes triggers parent reassessment of concrete progress,
not an owner stop or automatic new package. No owner elapsed-time limit.

Cost evidence must measure completed ground-day CPU/wall in the actual copied
consumer, excluding input preparation/serialization/traces and including state
and receipts. Failed/partial intervals never enter successful denominators.
Report target, measured cost, remaining whole-OFE gap and evidence limits.
Separate scientific PASS from costPASS and release qualification. Test the
candidate, not merely profile the old implementation.

Selected checks: isolated Rust method/guard/consumer tests, format and warnings-
denied lint, standalone cargo-deny and root dependency identity audit, source
binding, affected contract schema/A0/A1/A3/units checks, independent conservation
and protected-output comparison, real copied-consumer execution and repeated
CPU/wall measurements. Two complementary independent reviewers cover numerical
correctness and QA/evidence; same reviewers verify fixes. No fresh verifier wave.
Prototype-only behavior is unreachable from production; full production regression
belongs to any production-authority/cutover increment. If the authority edit
changes approved production behavior or reachability, classify critical and run
immediate full correctness regression before disposition; never silently narrow.

## State and custody

NEGATIVE FEASIBILITY RESULT: frozen four-case correctness and repeated timing
executed; two typed failures, independent reconstruction FAIL and decisive cost
misses. COMPLETE as a negative experiment; deployment is NOT_QUALIFIED.
At most2active children, no nested spawning, one writer per assigned source.
Parent owns all result-bearing runs, final evidence and local commit. Retain
source, inputs, exact executable, failed/successful raw evidence in this package;
build targets and scratch are disposable only after required custody is met.
Science implementation: existing physical laws IMPLEMENTED; candidate method
IMPLEMENTED; scientific acceptance NOT_QUALIFIED and cost FAIL. Calibration evidence NOT_APPLICABLE; identifiability
NOT_APPLICABLE for this numerical feasibility claim. All forcings are
ASSUMED_FOR_EXECUTION and DIAGNOSTIC_ONLY, never empirical observations.

Environment pin native-ground-joint-20261209 owns toolchain
8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49 until source,
executable and evidence are durable at disposition; release then. Proposed
build target /workdir/.cache/openwepp/native-ground-joint-20261209 and scratch
/tmp/owng-joint-20261209 are separate from retained package source.

Reference preparation runs only read-only extraction of existing committed raw
v2 evidence (not a new scientific run). tools/extract_reference.py checks the
source compressed SHA6c6154ba…b2ce5, retains all20cells/3360hourly endpoints and
observed event records, and fails on incomplete inventory. Parent command
session51179 writes artifacts/reference-extraction.log and
inputs/reference-hourly.json. This compact extract will be independently checked
before use; it does not repeat or replace prior per-elementary closure evidence.

## Selected candidate and prospective allocation

Static adviser `/root/joint_method_science` recommends one Bogacki–Shampine3(2)
integrator with FSAL, conservative existing conductive CFL, same physical flux
ODE in conserved litterM/H and soilH, augmented separate physical receipts,
and a single safeguarded Newton cold inverse. Parent adopts this candidate
within the authorized feasibility scope. No alternate candidate sweep.

Gross phase receipts must follow the cubic continuous trajectory, not fictitious
chronological RK stages. Partition litter cumulative conversion at caloric
boundaries and its quadratic derivative roots, and soil conversion at H extrema;
sum positive/negative increments separately. Replay/localize the earliest dense
physical crossing with the same integrator, preserving event grouping/rearming.
Stage and dense-path domain/support guards, directional vapor quadrature
monotonicity, independent component closure and rollback remain required.

Inverse uses the exact derivative of printed H(T), bracketed safeguarded Newton,
and verified signed endpoint probes to tighten a prospective residual/derivative
bound. Retain same-candidate width1e-10K and residual max(1e-6J/m2,1e-12sumabs),
with a shared96caloric-evaluation budget including probes. The signed numerical
bracket is not claimed to be an interval-arithmetic certificate. No old inverse
fallback. Details and all mathematical coefficients belong in canonical
experimental authority before implementation.

Prospective engineering aims (not new owner budgets or measured predictions):
ground200us warm/450us frozen/1100us mixed/2000us transition CPU/day, reserving
ET250us and remaining50/50/150/250us other-OFE work. Warm work hypothesis:
<=700full stage evaluations/day at~0.23us each, leaving~39us for controller,
estimator projection, extrema, closure and consumer work. Cold stages aim~0.5us
with probe/extremum costs charged. Retain exact caches for forcing invariants,
geometry/fixed masses and reusable projections, shared faces and FSAL; no physics
approximation. Actual full consumer timing, not these count hypotheses, decides.

Adviser cannot supply independent acceptance. Production v2 remains unchanged;
experimental authority and implementation are reviewed by distinct correctness
and QA reviewers. Reference extraction completed from the committed source;
its compact all20cell output remains reference evidence, not a new simulation.

### First authority/test checkpoint

Experimental section NG-JM-EXP-001 is drafted; productionv2 clauses unchanged.
Initial author red scaffold returned7failures via a universal MethodNotImplemented
stub and string-named obligations. Parent rejects that as insufficient numerical
contract evidence: returning Ok would satisfy every check. Replace with concrete
mathematical API inputs/expected outputs, support/error/rollback assertions, and
retain genuine preimplementation red logs. No numerical implementation has begun.
The referenced Newton progress predicate must be explicit before code; parent
proposes interior finite step with |Tnew-T|<=0.5*(hi-lo), else midpoint, with
residual-triggered signed enclosure probes and one96evaluation budget. Independent
correctness review will resolve remaining authority detail in the same checkpoint.

Independent first authority review by `/root/regime_correctness` accepted BS and
dense coefficients but held implementation for explicit RK RHS/receipt closure,
replay commit semantics, exhaustive support/hard-failure classification, Newton
progress/bracket rules, soil-phase LTE, cache invalidation and experimental
lifecycle bindings. All findings accepted and assigned to the same author.
The parent replaced the insufficient Newton displacement safeguard proposal:
a Newton evaluation must halve residual or contract bracket width to<=75%;
otherwise the same algorithm must next evaluate its updated bracket midpoint.
Residual-triggered enclosure probes require actual signed endpoint verification;
all evaluations share96budget. No result-bearing candidate run has occurred.

### Evidence interface for the candidate

Correctness harness retains the same seed/hourly state/receipt/identity fields as
the prior native-ground campaign, plus every accepted proposal's four projected
RK stage states, h, immutable prestate and accepted poststate/receipt, event keys
and relative times. Stage physical temperatures/phases permit independent
reconstruction from forcing/geometry rather than trusting producer derivatives.
Expose final replayed stages, not rejected/original stages mislabeled accepted.
Trace-off execution must produce the same hourly result and atomic failure.
Parent's independent checker will reconstruct stage physical fluxes, RK stage
and endpoint conserved states, component integrals, cubic phase variation and
closures. It will deliberately perturb a face/receipt to test rejection. The
existing independent Python constitutive/flux functions are reusable authority
calculations; its Euler-only step routine is not a validator of this candidate.
Retain enough metadata to classify a failed cell honestly and continue recording
the other three; no failed partial days enter timing denominators.

After two unsuccessful author/test cycles, parent reassessed and split the work:
parent completed the bounded authority corrections and `/root/ground_cost_finish`
owns concrete red tests. This changes execution ownership, not scope/acceptance.
The parent found wrong BS exponential expected values, a roots-as-input identity
API and string inverse cases in the second scaffold; none is accepted evidence.

Same-review authority verification by `/root/regime_correctness`: PASS.
The isolated EXP invariants, stage projection/passive directional integrals,
retry/hard-failure table, final replay admission, and full Newton fallback and
progress rules now resolve prior findings. Operational production v2 remains
unchanged. This authority PASS does not admit implementation until concrete
expected-red tests pass review. Direct A0 admission and affected SC unit lint
passed; after the final safeguard wording, refresh the authority fingerprint.

## Implementation gate admitted

Same-review `/root/regime_correctness` accepts the repaired experimental authority
and concrete expected-red tests. Eight tests fail solely because numerical APIs
are unimplemented; mathematical outputs, inverse phase/bounds/signed enclosure,
numerical tolerances, identities and real mutable rollback are now checked.
The32existing authority/unit-contract tests pass (run
b01c2697-9bfd-44a8-96ae-9a475ac8ce8c), direct A0 admits the authority, and SC unit
lint passes. artifacts/preimplementation-gate.json binds authority, red source
snapshot and logs before numerical implementation. This is implementation
admission, not scientific or final test acceptance.

Parent authorizes `/root/ground_cost_finish` to implement the selected isolated
candidate, copied real consumer and correctness/timing harness under the canonical
experimental section. No new method/tolerance choice is delegated. Parent retains
result-bearing launch and independent evidence integration. Required candidate
traces expose all four stage states and accepted replay data for reconstruction.

### Implementation correction and clarification

Parent inspection rejected the first green helper increment: its inverse was
96 plain bisections, not the contracted safeguarded Newton algorithm, and its
4096-point cubic scan could miss interior crossings. Eight passing helper tests
therefore do not establish implementation acceptance. The failed source remains
local pending replacement; `/root/joint_method_implementation` takes sole source
ownership after the previous implementer returned without a correction.
The full physical column, consumer binding and campaign remain NOT RUN.

Independent `/root/regime_correctness` identified textual ambiguity in "every
receipt component" for LTE. The parent clarified canonical experimental text
before any scientific run: LTE covers augmented physical directional/face
integrals and projected state components; gross conversions belong to the high
dense trajectory and retain closure/reference acceptance. No low dense method
is introduced. Same-review `/root/regime_correctness` verification PASS: the
clarification is unambiguous and does not change the selected method.

Parent authored the independent stage/RK/receipt/dense-phase/closure checker in
tools/check_candidate.py using prior independent Python constitutive functions,
never producer Rust. Its synthetic four-stage control and deliberate face/flux
corruptions pass their expected outcomes (artifacts/candidate-checker-selftest.json).
This is checker evidence, not a candidate physical run. `/root/joint_evidence_qa`
owns independent checker/reference/evidence review and later final evidence review.
inputs/candidate-protocol.json retains the prior physical inputs/acceptance and
9x32 timing, selecting exactly four practical cells; the16 refined references
remain reused evidence. The executable and protocol have not yet been frozen.

Refreshed A0 and affected SC unit compliance pass after the LTE clarification.
An accidentally unscoped unit lint returned43 findings in other contracts;
artifacts/authority-units-unscoped.log preserves that failure, and
artifacts/unit-lint-existing-findings.json confirms every implicated contract,
the lint script and registry are byte-identical to entry d4eabefaf. No unrelated
contract repair is included. Targeted result is retained separately in
artifacts/authority-units-clarified-targeted.log.

### Independent evidence review corrections

`/root/joint_evidence_qa` reviewed reference/extraction/checker scope, not the
moving Rust candidate. Accepted findings: bind reused protocol/calculation
identities, independently reconstruct dense-domain extrema, prospectively verify
timing denominators/failed attempts, extend adversarial checker tests, and bind
extraction to the actual4x5 reference matrix and complete terminal support.
Parent implemented these fixes; same-review verification PASS. The extraction
rerun retained the exact compact-reference hash and complete inventory.
check_timing.py requires four cases x nine repetitions,32 requested batches,
attempted/completed batch counts and actual completed intervals/days. Failed
repetitions retain raw costs but yield no successful per-day cost. Self-tests
reject incorrect denominators, partial success, missing/duplicate repetitions,
and verify exclusion of failed-attempt cost. The producer must emit the added
attempted_batches/completed_intervals fields before its source freeze.

QA additionally requires binding actual candidate/protocol/executable identities
before measurement. tools/run_candidate.py now validates the final freeze before
and after execution and retains argv/exit/raw hashes; both scientific and timing
checkers require its run receipt. Provenance mutation self-tests pass. No final
freeze exists yet; code is still changing, and no scientific command has run.

### Physical implementation checkpoint

Compiled fixed-support BS stage/RHS and separate directional/face quadrature now
exist in source/candidate/native_ground_joint.rs. Parent rejected an initial
negative-mass clamp and missing aggregate vapor-energy rates; both were repaired,
and focused proposal/cold-inverse tests pass. The original cold inverse test had
80kg/m2 in a0.1m45kg/m2 liquid pore capacity; candidate test geometry now uses
0.1/0.2/0.4m with20/40/80kg/m2. This is test domain repair, not relaxed physics.
The candidate currently still contains the copied v2 evolution and is NOT an
accepted end-to-end candidate. Its deletion/replacement, litter dense conversion,
event replay, adaptive controller and consumer/harness remain implementation work.
Dense soil-H extrema/phase accounting and typed support variants compile but are
not yet integrated. Cargo check is build evidence only.

Helper independent review `/root/regime_correctness` of SHA994ce331… is HOLD:
pre-callback stage finiteness/low endpoint, log-domain inverse cap, scale-free
cubic degree classification and overflow handling, failed-probe signed-bracket
updates, explicit physical grouping support, and affine inverse derived guards
remain required fixes. The reviewer accepts the tableau and bounded Newton
progress/counting structure, not final helper correctness. Same implementer owns
fixes; same reviewer will verify them. Nine helper test passes do not waive these
source findings. Parent continues smaller concrete implementation increments
after repeated partial agent returns; this is execution reassessment within the
same package, not permission renewal or a claim of scientific infeasibility.

### Integrated candidate and prefreeze review

Parent took physical-column integration after repeated partial implementer
returns; the implementer finished helper corrections only. Candidate evolution
is now exclusively BS3(2) in source/candidate/joint.rs, with copied canonical
constitutive/validation/closure code, the real copied consumer and campaign.
Superseded Euler advancement and bisection were removed from the candidate;
reference copies remain historical source, not linked alternatives. Local FSAL
is limited to one immutable forcing/parameter invocation, validates state
identity and new support, and is cleared by every rejection or event.
Latest integrated run passed31column/consumer tests plus1harness matrix test;
helper9tests pass. Independent numerical review continues before freeze.

Correctness review accepted final helper source e2951ce6… after all guard fixes.
Integrated findings accepted and repaired: dry-endpoint dense excursions,
zero-mass false phase roots, tangent contacts, tiny-M onset overflow, and actual
proposal tableau/order/component tests. Simultaneous grouping required an
explicit prospective authority refinement. Science adviser
`/root/joint_group_resolution` recommends localizing completion of the earliest
occurrence group, not any first crossing; parent adopted that bounded correction
within the same method before implementation/results. Canonical EXP text now
defines occurrence ordinals, nontransitive1us grouping, partial-group lo updates,
final membership/priority verification,64sharediterations and endpoint delay
<=1us. The adviser cannot accept the design; same independent reviewers will.

The first standalone cargo-deny failed on missing first-party licenses/path
versions and three current serde_json1.0.150 advisories (RUSTSEC-2026-0649,
0650,0659). Local manifests now retain Apache-2.0 and explicit path versions;
the isolated harness pins patched serde_json1.0.157. This documented version
deviation from the root lock adds no dependency family and affects JSON I/O
outside timing, not physical equations or production. All other registry
versions/checksums remain root-pinned. Root dependency remediation is an existing
release concern outside this experiment; no waiver or root manifest change is
made here. Failed audit and repair log are retained; repeat audit pending.

### Terminal premeasurement admission

Correctness reviewer `/root/regime_correctness` admits current helper9cd64b9e
and joint23e1b8a2 after numerical/controller fixes and direct evidence: helper9
tests and all-target lint, candidate37library+1harness tests, warnings-denied
all-target lint, format and release build PASS. Retained failed terminal logs
show a mechanical test refactor typo; corrected log is
artifacts/prefreeze-validation-corrected.log. Dependency repaired audit PASS.
Final A0 and affected unit lint PASS in authority-final-*.log.
The generic fixed-size helper remains an expected-red mathematical scaffold;
the dynamic physical-column integration binds real owners and receipts and is
separately protected by integrated tableau/order tests and independent Python
reconstruction. It is not an alternate kernel or fallback selector.
QA reviewer `/root/joint_evidence_qa` accepts gzip provenance for correctness;
timing evidence remains uncompressed JSONL with explicit early compressed-input
rejection. Scientific inputs/acceptance are unchanged. Actual source inventory,
protocol and durable executable will be bound in inputs/freeze.json before runs.

## Measured result and negative-study disposition

The frozen candidate is NO-GO for production. One four-case correctness campaign
and the planned9x32 timing protocol executed with pre/post source, executable
and protocol identity verification. Timing failures stop their first attempted
batch in each repetition and never contribute per-day performance denominators.

| Case | Seven-day completion | Median ground CPU / wall us per day | Whole-OFE CPU ceiling, including ET250us |
| --- | --- | --- | --- |
| dry_warm | FAIL: hour68, NG-E-004 nonadvancing support; rollback equal | Unqualified; partial runs excluded |500|
| wet_warm |168hours complete|7218.000 /7220.354|500|
| frozen_ground |168hours complete|15138.378 /15144.279|750|
| freeze_thaw | FAIL: hour8, NG-E-004 dense root arithmetic; rollback equal | Unqualified; partial runs excluded |2500|

Successful-case timing uses9repetitions x32complete seven-day consumer batches
(2016completed days/case). Ground alone exceeds the generous post-ET remainder
by~28.9x wet and~30.3x frozen. Remaining CPU after ground+ET is−6968us wet
and−14638us frozen before any other OFE work. Whole-run/scaling/RSS/default
qualification remains unestablished. Prior ground-only baseline was7955us wet
and55062us frozen: speed improvements do not establish deployability.

Protected hourly state/temperature, daily and cumulative-prefix phase/vapor
screens PASS for the two complete cases; dry/transition are UNRESOLVED. This
limited screen does not waive the failed independent per-step reconstruction.
The full independent checker exited FAIL at wet_warm interval16 step5, raw
line3679: directional liquid-out cubic endpoint derivative computes
−1.18329e−30 in independently expanded Python arithmetic versus0 in producer
Horner arithmetic. QA identifies an evaluation-order discrepancy at zero, not
a physically material reversal. No post-result tolerance, endpoint normalization
or authority amendment is applied; the frozen predicate remains failed and
scientific acceptance NOT_QUALIFIED. The checker stopped there, so subsequent
per-step reconstruction is NOT COMPLETED. This is an evidence limit, not a PASS.

Primary evidence: inputs/freeze.json; artifacts/candidate-correctness.run.json,
candidate-correctness.jsonl (lossless gzip retention permitted),
candidate-terminals.json, candidate-reconstruction.stderr.log,
candidate-protected-comparison.json, candidate-timing.run.json,
candidate-timing.jsonl and candidate-timing-summary.json. Frozen executable is
artifacts/native-ground-joint-campaign. All source remains isolated from the
production workspace. No production Rust/manifests/lock or default changed.

The study can close as a negative feasibility result, not successful model
qualification. Cost is already decisively beyond the owner ceiling; further
solver elaboration is not justified by this result. Any successor must first
provide a bounded, credible ground-cost reduction case against250us warm and
500us frozen generous post-ET remainders, preserve scientific obligations, and
carry the two completion failures plus floating-zero admission issue explicitly.
No replacement implementation/default cutover is authorized by this outcome.
Final complementary reviews accept only the negative-study disposition; source custody is verified.

### Independent terminal QA

Ran/static `/root/joint_evidence_qa`: PASS for bounded negative-study
disposition only. Reviewer verified frozen raw SHA f3032b…b3684, four
trace-equivalent terminals,9failed repetitions per incomplete case with zero
successful cost denominator, and288batches/2016days for each complete case.
Confirmed wet/frozen protected-output error+spread fractions0.2852/0.2564 and
NOT_QUALIFIED aggregate. Located first independent reconstruction discrepancy
at wet interval16 step5 (line3679), h=4.3992423078895377e-4s:
liquid-out cubic endpoint derivative−1.1832913578315177e-30 versus producer0.
Reviewer explicitly supports retaining failure without predicate relaxation;
future authority must adjudicate floating-zero semantics before changing either
implementation. No inference of a physical defect from this tiny residue.
All source/checker fixes were verified by the same complementary reviewers;
science/group advisers did not serve as acceptance reviewers.

Terminal affected authority regression rerun:32/32PASS, Nextest
755f19e5-226c-4de1-a7d3-7d4a6528f346, artifacts/authority-terminal-tests.log.
Final diff reconciles only isolated package source/evidence, experimental
SC-NATIVEGROUND clauses/registry, and navigation. Production clauses and
Rust workspace remain unchanged; full-workspace regression is not triggered
by this unreachable experiment and was NOT RUN for this package.

### Independent terminal correctness and closure

Static/read-only arithmetic review `/root/regime_correctness`: ACCEPT complete
negative feasibility NO-GO; no blocker to study closure. Full response retained
in artifacts/correctness-review.md. Dry failure establishes support below1ns
but not which soft predicate drove reductions. Freeze-thaw establishes hard
root admission failure but the frozen taxonomy loses RootAmbiguity versus
nonfinite subtype/context. Both are diagnostic limits, not proven physical
defects. Any successor should retain last rejection class/h and root subtype
before measurement; no post-result normalization/retry change is adopted.

Disposition COMPLETE_NEGATIVE_EXPERIMENT. Scientific NOT_QUALIFIED; cost FAIL;
production/default activation NOT_AUTHORIZED. Both independent reviewers accept
this bounded disposition. No unresolved implementation repair is established
that warrants extending this cost-infeasible candidate in the present package.

Durable custody: package source/locks/protocol/freeze and exact executable,
losslessly compressed correctness raw (candidate-correctness.jsonl.gz), original
raw-byte run receipt, uncompressed timing and failed/passing logs are retained
in this package. compressed-custody.json verifies decompressed raw identity.
Binary and compressed trace use local Git LFS custody. Retention owner is this
package; retain alongside the negative feasibility decision. No remote custody
or push is claimed. Disposable external target/scratch are not required for
recovery. Package Nix pin native-ground-joint-20261209 released successfully
after durable executable/source/evidence copy; no global cache cleanup performed.
