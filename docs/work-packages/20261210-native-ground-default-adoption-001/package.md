# Retained native-ground implementation: default adoption

## Owner intent and current disposition

The owner requested: “okay. so let's make the prior implementation the default
implementation”. This authorizes actual default adoption and supersedes the
previous experiment's no-activation scope restriction. It does not select the
rejected adaptive EXP005 candidate, authorize another optimization campaign, or
remove scientific/domain/transaction guards.

Discovery base: `bf0bd3e9e`; implementation base: `64e15e1fe`, main,
`/workdir/openWEPP-ecohydrology-reset`.
Intent: integration and default activation of the retained production V2
NativeGroundConsumer, preserving native vegetation and snow/energy ownership in
the intended release, with ecohydrology deferred.

Current disposition: bounded material-transfer increment COMPLETE; overall
cutover INCOMPLETE / SCIENCE HOLD. Implemented source is main03816e9c6, with
2585/2585 full-profile tests PASS on that frozen clean commit. The persistent
consumer now belongs to the orchestrator and accepts conservative soil liquid
events. Actual lane/day integration and all-weather default activation are not
implemented. The owner-approved snow-extension development was executed and
independently reviewed: the proposed deposition rule was rejected, and complete
cover-history/area-allocation authority remains unresolved. No new optimization
or tolerance sweep; no unsupported physical branch was activated.

## What already defaults to the retained implementation

Static: `crates/openwepp-hillslope-orchestrator/src/native_ground.rs::NativeGroundConsumer::new`
(now reexported by runner for API compatibility) constructs the retained practical profile and `consume_staged` directly calls
`advance_native_ground_with_profile`. There is no selectable adaptive EXP005
implementation in this production API. EXP005 remains a disconnected experiment.

The full-model default is a different surface:
`crates/openwepp-runner/src/api.rs::HillslopeRuntimeSelectionPolicy::resolve`
selects `DirectProductionExecutor`. Normal hillslope execution builds a
DirectRunFrame and DirectProductionDayInputBuilder, then calls
`execute_direct_publication_stream`. It never constructs/calls NativeGroundConsumer.
Watershed supervision launches those same hillslope jobs; it has no separate
native-ground selection switch.

## Concrete cutover prerequisites

| Surface | Existing source | Missing join or authority |
|---|---|---|
| Lane construction | runner `hillslope/direct_publication/day_input_and_helpers/00_builders_and_authority.rs`, DirectProductionLaneDayInputAuthority | Explicit native litter/soil parameters, calorically valid initial column, boundary provenance; no invented defaults |
| Persistent day transaction | orchestrator `direct_runtime/00_core_frames.rs`, DirectLaneFrame | NativeGround state, interval identity/cursor and receipts integrated into day commit/rollback |
| Forcing / ownership | runner DirectProductionDayInputBuilder and orchestrator `direct_runtime/01_publication.rs`, DirectPublicationDayInput | Authoritative subdaily forcing and exactly-once vegetation/snow/hydrology handoffs; existing fields do not constitute this native column |
| Rain / soil-water changes | SC-NATIVEGROUND-001 sections State/Algorithm/Invariants | V2 rejects rain, infiltration/runoff and terminal material packets; soil layer mass is fixed absent a future authorized receipt |
| Snow / exposed-ground transition | SC-LANDSURFACEENERGY-001 revision 3 and SC-SNOWENERGY-001 | Continuous zero-ground-snow boundary remains unresolved; material enthalpy, unallocated energy and remaining interval need one real atomic receiver |
| Default publication / watershed | hillslope execution/output path and watershed_supervisor | Actual consumer reachability, persistent state/receipt publication and evidence that superseded compatibility mutations no longer own those fields |

SC-NATIVEGROUND-001 lines 124–128 and INV-NATIVEGROUND-003 require typed rejection
of unsupported rain/snow/terminal inputs. SC-LANDSURFACEENERGY-001 revision 3
explicitly identifies the unresolved continuous zero-ground-snow boundary; its
OBL-LANDSURFACEENERGY-P-006 prohibits implementing that branch before a canonical
regime is selected. Removing the old package-level no-default restriction does
not define these missing physical exchanges. A synthetic zero-rain/zero-snow
replacement, fixed soil mass after infiltration, silent compatibility fallback,
or energy discarded at snow disappearance would not satisfy this request.

The retained V2 consumer already implements receiverless litter capacity handling
and typed NG-E-003 with rollback. The missing EXP005 capacity route is not a new
implementation task for this selected baseline.

## Execution sequence and acceptance

1. Recover the actual consumer/selector and authoritative input/state boundaries
   (completed static extraction). Confirm retained practical default, unsupported
   weather guards and transaction rollback with targeted existing controls.
2. Resolve the rain/material and continuous snow/ground receiving authority before
   dependent production edits. Preserve supplied enthalpy and exact-one owner;
   this is model coupling work, not solver optimization or a tolerance change.
3. Add source-owned lane parameters/state, request/receipt transport and persistent
   transactional day integration. Do not add an unconsumed interface and label it
   a cutover. Bound any explicitly supported physical regimes before iteration.
4. Amend owning canonical activation/ownership contracts, add contract-derived
   tests with pre-implementation evidence, then activate actual model consumption.
   Remove superseded ownership in the same cutover; do not add a solver fallback.
5. Verify real hillslope and watershed runs across dry, rainy, snow-covered and
   snow-disappearance days, state continuity/restart, typed failures, atomic
   rollback, independent mass/energy receipt reconstruction and no duplicate owner.
   Production activation requires two complementary independent reviews, current
   A0/A1/A3 checks and immediate full-workspace correctness regression, format,
   strict Clippy and applicable consumer/serialization checks.

This sequence is the concrete path to the owner's default request, not a claim
that activation has happened. No default can truthfully be enabled merely by
changing an enum or removing a default-off comment.

## Cost and evidence limits carried forward

Retained V2 consumer median ground-driver CPU/day from the prior frozen comparison:
dry warm 4.4523 ms, wet warm 7.9691 ms, frozen soil 54.9866 ms, freeze–thaw 62.9742 ms.
The final adaptive experiment was 2.35–4.33 times slower and is not selected.
Recorded per-day benchmarks remain 500 us representative, 750 us frozen,
1500 us mixed and 2500 us transition; ET's 250 us share is included in the original
whole-OFE target. These ground-driver measurements exceed those benchmarks and
are not full-model throughput/scaling/memory measurements. The owner has selected
adoption despite the remaining cost gap; no further optimization is proposed.

Existing independent seven-day evidence is snow-free/rain-free detached-column
validation, not an authentic native hillslope/watershed or positive-snow cutover.
Full-workspace 2,580 tests previously passed on identical production source.
Existing dependency advisories remain an unrelated recorded qualification limit.

## Discovery and checks

Read root/crate/work-package/science guidance and affected contract sections.
Read-only extraction by `/root/default_adoption_seam` and
`/root/default_adoption_authority` independently confirms the absent runtime join
and explicit unsupported-weather domain. Their extraction is not acceptance
review of an implementation; none has been written.

Selected targeted command: `cargo nextest run -p openwepp-runner -E
"test(native_ground::tests::committed_state_persists_across_contiguous_requests)
| test(native_ground::tests::negative_matrix_atomic_batches_discard_state_lineage_and_traces)
| test(native_ground::tests::negative_matrix_capacity_without_receiver_is_atomic)"`.
Ran: 3 selected tests PASS (301 unrelated tests filtered), including the matrix
that explicitly rejects positive snow and rain and verifies complete rollback.
The positive contiguous-state control and exact-capacity rollback control also
PASS. Raw log: `artifacts/retained-domain-controls.log`. Production source is
unchanged from base bf0bd3e9e.

At the prior discovery boundary, no physics, canonical authority, dependency,
fixture-cohort or numerical acceptance change was introduced. That boundary ran
documentation/path checks only beyond the three controls above. Its full
activation validation was NOT RUN. The implementation continuation below adds
v8 material-event authority and code; neither source investigation nor its
bounded API checks substitute for full activation evidence.

## Prior discovery disposition (superseded as an execution stop)

At the discovery boundary the owner's default request was not fulfilled: normal hillslope/watershed default
execution remains unchanged. Supported native-ground API calls already use the
retained implementation; no cosmetic selector/comment change is presented as
activation. The hard blocker is the absent all-weather/state/receipt coupling,
including canonically unresolved snow/ground receiving physics. This is distinct
from the already settled solver choice and measured cost gaps.

This record preserves the concrete cutover sequence and verification boundaries.
It does not authorize guessing rain/snow physics or skipping the native ownership
requirement. Available existing production guards were verified rather than
removed. No production implementation, scientific-authority amendment, new
parameter/calibration or dependency change was made. Consequently no new
production/default claim or full activation campaign is reported.

## Authorized implementation continuation

Owner: “let's proceed with implementing cutover requirements”. Work through
canonical coupling admission, implementation, integration, required correctness
checks and independent review; do not stop at the earlier discovery record.
Default activation is authorized when its implemented physical domain/ownership
requirements pass. Missing authority blocks dependent physics, not available
transaction/state integration work. No new optimization package, alternative
solver family, empirical default parameter invention or deferred ecohydrology.

Assignments: /root/cutover_science advises on the named continuous zero-snow and
rain/material receiving blocker, using retained primary-source evidence; the
adviser cannot independently accept its design. /root/cutover_state_impl plans
and then solely writes the actual persistent-lane/day consumer integration after
contract-first admission. Parent owns canonical amendments, evidence and two
independent complementary reviewers. At most two active children/one Rust writer.

Initial implementation surfaces: canonical native-ground and affected snow/LSE
contracts; orchestrator direct lane/day frame and executor; runner source-owned
input authority, existing native consumer and actual publication path; focused
contract/transaction/runtime tests. Declare exact operand lineage and test
predicates with each admitted slice before numerical edits. No production
implementation is yet claimed by this continuation note.

### First implementation increment: shared transactional owner

Intent declared before implementation: relocate the existing consumer, identities,
requests and reports from runner into hillslope-orchestrator, preserving the
runner public reexports. This removes the dependency-cycle obstacle to persistent
lane ownership. It is behavior-preserving; no new physical regime, day execution,
source default or activation is claimed. Existing state/batch/replay/profile and
unsupported-weather tests follow the owner; runner compatibility is checked.
Selected checks: both crates' native-ground tests, workspace formatting, strict
affected-crate Clippy, and independent review of relocation/API continuity.
Existing canonical V2 equations and guards remain applicable without amendment.

Static adviser findings: SC-CLIMATE v24 already defines phase-temperature rain
packets with supplied enthalpy. SC-SOIL v31 defines paired material mass/energy
updates and upwind liquid transfers. SC-WATBAL additionally requires depression
retention to enter soil: ingress is rho_w*(I_GA+D_ret), not infiltration alone.
Every hydrology/ET loss needs an energy counterpart; a day-end mass overwrite is
invalid. The actual current day builder lacks the full native forcing/parameter
source, so construction needs an explicit input schema, not guessed atmospheric
bands, phase temperatures, soil caloric parameters or snow geometry.

The adviser identifies three remaining snow selections: finite-depth radiation
including substrate transmission/reflection; cover history under sublimation and
deposition; and resolved density/compaction, liquid transport and conservative
thermal remapping. The retained CLM/common-litter-node study does not qualify
these omitted processes. Adviser continues targeted source resolution while the
shared-owner prerequisite is implemented. Adviser is not an acceptance reviewer.

### Second increment intent: conservative soil material events

Prospective SC-NATIVEGROUND v8 now declares a bounded, real timestamped soil
liquid-event capability integrated into the persistent consumer. Adviser
/cutover_science confirmed SC-SOIL v31 supports such an actual event, but not
relabeling continuous daily hydrology as instantaneous. No hydrology scheduler
or rain/snow/default activation is inferred. Required preimplementation vectors
cover independently reconstructed layer/system mass, signed energy and event
phase conversion; explicit external donor lineage; internal actual-donor energy;
common-prestate liquid bounds; pore/domain failures; exact cursor/replay and
late failure rollback; next thermal interval consumption. Two complementary
independent reviews are required before acceptance. Existing numerical tolerances
and physical laws remain; no new solver or optimization.

Ran: direct preimplementation A0 admission PASS, 45 contracts / 3 science
surfaces, base64e15e1fe plus working diff. Raw log
`artifacts/material-preimplementation-a0.log`. This checks registry/path/lifecycle
admission; prospective v8 still requires independent scientific review, tests and
implementation evidence. It does not constitute default activation admission.

### Source resolution and pending snow model direction

Static: /root/cutover_science resolved available finite-layer optical equations
and data, plus existing Stage-3/SNOBAL resolved geometry/conduction/liquid
retention. Fixed spectral choices (VIS delta-Eddington; NIR hemispheric mean)
are prospective physical branches; error-driven switches/zenith perturbations
and unqualified absorption clamps are not adopted. Snow-covered optical mass
needs an explicit covered-area basis (tile mass divided by cover), not silent
reuse of a source with a different effective column convention.

Ran: retrieved both UCAR SNICAR tables and checked adviser-reported SHA-256
identities. Files and URL/hash/size metadata retained in `inputs/snicar/` with
`source-manifest.json`. These are primary input custody, not a production
radiation implementation or scientific acceptance result. Release owner is this
package; retain with the source selection until its mapping is resolved.

Scientific choice identified: source-defined cover history does not
establish the proposed all-ice-loss rule under sublimation or an accumulation
rule for deposition on existing snow. Parent requested owner direction
asynchronously under bounded-agent-execution's prohibition on new scientific
methods solely from a package objective. Deposition on exposed litter remains
with litter. The owner subsequently selected “Develop and review this extension”. This
resolves the permission boundary: develop the all-loss depletion / existing-snow
deposition-accumulation extension and obtain independent review. Exposed-litter
deposition remains with litter. Source/input and material-state work continues.

Relocation edit-loop evidence reported by /root/cutover_state_impl: pinned-wrapper
format and two-crate cargo check PASS; orchestrator native-ground 27/27 and
runner native-ground 7/7 PASS. V8 preimplementation missing-API expected-red
compile retained at `artifacts/material-consumer-expected-red.log`; no production
material API existed at that test boundary. Implementation/review in progress.

### Verification selection for the material increment

Conservation/state/public API consequences select two independent reviewers.
Primary /root/cutover_correctness reviews authority, actual donor/receiver physics
and transaction correctness, with independent numerical reconstruction. QA
review covers negative coverage, API compatibility, evidence and claim limits.
Both inspect terminal diff and verify their accepted fixes.

Selected immediate critical-increment command: workspace nextest `--profile full`
after focused material/native tests, alongside workspace formatting, strict
affected-crate Clippy, affected doctests, direct A0 and SC-unit compliance.
No constitutive equation changes: existing constitutive tests remain applicable,
new material closure/phase/guard controls cover changed A1 obligations. Current
authority registry/required-suite and unit controls are included by the full
profile; required-case bindings, cohort fixtures and thresholds are unchanged.
No dependencies/lockfiles/manifests change, so dependency-policy rerun is not
triggered by this increment. No report/serialization/publication surface is
changed, so assurance reports remain unqualified for full cutover; actual
hillslope/watershed qualification is still an unmet package requirement.

Scientific tests retain contract closure limits, both positive/negative controls,
and uncancelled directional operands. Full result-bearing native hillslope and
watershed adoption runs cannot be substituted by this bounded API validation.
The earlier frozen v7 experiment remains recoverable at its own committed source;
its manifest is not rewritten to bind this new v8 working tree.

Internal reassessment: original writer exhausted its available context while
material receipts/closures remained incomplete. Reassigned the unchanged scope
to /root/material_completion as sole Rust writer, preserving all existing work,
expected-red evidence and primary findings. No owner budget or scientific
acceptance reset; supported next action is completing the specified closure
implementation and negative controls. Primary reviewer remains
/root/cutover_correctness and verifies fixes against the terminal source.

Environment custody: package-owned Nix pin `native-default-adoption-20261210`
retains toolchain8729918aaf36c29c9a7ebfb18ae205b109e499bb8f08b02a0ae38b631c736c49.
Owner is this active package; release when remaining coupling/default checks no
longer require recovery. Shared caller-owned build cache
`/workdir/.cache/openwepp/targets/final-authority` is reproducible build output,
not irreplaceable scientific source or evidence. No frozen historical artifacts
or environment pins were removed.

### Independent review findings (open until verified)

Primary /root/cutover_correctness, Static: v8 material equations coherent with
SC-SOIL v31 for actual instantaneous events. Accepted authority clarifications:
provider-issued immutable event ID denotes the entire ordered payload; event
IDs may include zero without changing the existing nonzero thermal-ID guard;
closed typed transfer kinds exclude unsupported kinds rather than claiming an
unreachable NG-E-003 branch. Parent amended canonical text; same reviewer
checks final wording.

Primary early source findings: missing public exports and receipt identity/
lineage/prestate/phase/closure fields; missing explicit donor-temperature domain;
unauthorized overdraw epsilon. Writer assigned fixes. Subsequent closure review
found net dm/dh scaling, mixed mass-family scales and hardcoded internal-pair
zero residuals. These are blocking until every directional operand and
independently stored debit/credit contributes to the appropriate residual/scale.
No partial passing positive test is acceptance. Full fix verification remains
with the same primary reviewer.

Primary Ran: independent observed-API witness and independent arithmetic
reconstruction PASS in `artifacts/correctness-native-ground-witness/`. Warm
ingress: Tpost280.109653005969K, W10.4/I0kg/m². Cold independent 200-iteration
bisection: Tpost260.738627929306K, W4.743890338055/I15.756109661945kg/m²;
event freeze0.428618642287kg/m², melt0. Supplied incoming H includes a
+0.001J/m² calorically admitted perturbation and was credited unchanged.
Reviewer-owned `observed.txt`, `independent_check.py` and `independent-result.txt`
retain actual API observations and independent comparison. This is bounded
material-event evidence, not a full-model hydrology or snow qualification.

Owner-approved next scientific increment: define the bounded fractional-cover
state/history and vapor extension with explicit provenance/inference, immutable
trial updates, zero-store/domain limits and independent vectors before any
production adoption. No silent promotion of incomplete radiation, thermal remaps
or all-weather default follows approval of the cover-history selection.

### Approved snow-extension development: prospective witness protocol

The owner approved development and independent review, not automatic scientific
acceptance. Adviser /root/cutover_science identified two testable issues in the
requested extension. Before measurement, freeze these arithmetic witnesses:
(1) f0=.25, accumulation10kg/m², k=.1m²/kg; compare finite tanh updates for
1,2,16,1024 partitions against the continuous limit
f=1-(1-f0)*exp(-k*a), including arbitrary partitions of that exact limit.
(2) f0=.5, covered-only deposition d=.1kg/m²/s, k=.1m²/kg, 100s, no
snowfall/solid spreading/exposed-ground snow deposition. The proposed existing-
snow accumulation rule gives df/dt=k*d*f*(1-f); quantify the acquired geometric
footprint despite no declared spreading process. Global mass conservation does
not establish spatial ownership. This is a diagnostic of the proposed rule,
not production snow code or an empirical calibration test.

Candidate correction for review only: covered-only deposition increases S but
keeps f fixed and rescales Wmax by Snew/S, preserving S/Wmax; at S=0 no
covered-snow deposition exists and exposed deposition remains litter-owned.
This changes the requested deposition rule and cannot be silently substituted.
The all-loss depletion extension remains a constitutive inference needing
review/qualification. No refreeze or litter-overflow gains are silently assigned
snowfall cover behavior. Retain all existing canonical snow holds; a new bounded
SC-SNOWCOVER is the appropriate future authority if a complete component is
adopted, not whole-contract promotion of the unresolved SC-SNOWENERGY draft.

Record raw arithmetic in `artifacts/snow-cover-extension-witness.py` and JSON,
then require independent correctness and QA review of the source/inference and
claims. No production snow code is changed by this diagnostic.

### Terminal review reconciliation and frozen-source verification

Primary /root/cutover_correctness: bounded material source correctness APPROVED.
Same reviewer verified all fixes and ran five selected material/frozen controls
and independent warm/cold public-API reconstruction. Final negative vectors now
separate projected-liquid from total-water bounds (cold M40/out20kg/m²), and
exercise actual admitted 250K liquid egress: NG-E-004, exact consumer/replay
rollback, same event ID accepted on a subsequent valid ingress. The earlier
claim that every thermal-domain failure was unreachable was incorrect: bounded
convex ingress does not imply bounded-temperature liquid egress from frozen soil.
No physical guard or acceptance vector was waived.

QA /root/cutover_qa: no remaining static public-API/maintainability blocker;
corrected frozen-egress control accepted. Conditional acceptance requires final
focused evidence and frozen-source full regression. Parent Ran terminal nextest
39/39 PASS (`artifacts/material-native-terminal.log`), format check and strict
two-crate/all-target Clippy exit0 (`material-fmt-terminal.log`,
`material-clippy-terminal.log`). Affected doctest command exit0, zero doctests
in either crate (`material-doctests-final.log`). Earlier Clippy failures remain
in separate artifacts; no inherited-lint waiver was used.

First full-workspace attempt: FAIL, 2583/2584 PASS, 38 profile skips,
678.342s. `cqr_quality_evidence_self_test_passes` detected source changes during
independent inventory while review fixes were being applied. This is invalid
source-binding evidence, not a passed full gate or diagnosed product regression.
Raw failure is retained in `artifacts/material-full-workspace.log`. The command
completed naturally (a later cancellation attempt found the process already
exited). Correct execution is a fresh full profile after committing/fixing the
exact source and prohibiting concurrent source edits. No acceptance is inferred
from the 2583 successes.

Snow diagnostic: primary independently recomputed the corrected witness and
verified pinned source hashes; QA reproduced the arithmetic and checked claim
limits. Diagnostic APPROVED; snow-cover production promotion NOT APPROVED.
Covered-only deposition-as-accumulation is rejected for inventing footprint
without a spreading process. Finite tanh accumulation is source-discrete and
partition dependent; the exponential continuous limit is an explicit inference.
All-loss depletion is also an inference: aggregate loss does not determine its
spatial distribution. Fixed-footprint proportional history rescaling preserves
the selected curve but assumes a subgrid distribution response not established
by the retained source's maximum-history update. No snow model is silently
adopted, and full weather/default activation remains unqualified.

The first correction diagnostic used inconsistent S/Wmax/f and then omitted the
covered-to-tile area factor. Those failed fixtures are preserved as
`snow-cover-extension-witness.initial.*` and
`snow-cover-extension-witness.history-corrected-before-area-fix.*`. Current
witness uses explicit test-only N20 (not a production default), inverse-derived
Wmax, tile increment f*d*t=5kg/m², S10→15 and Wmax3496.164409770922→
5244.246614656383, preserving f=.5. This is unit/algebra evidence only.

The frozen-source verification planned at this checkpoint is completed below.
Overall cutover remains
incomplete: lane/day integration, forcing/schema, continuous hydrology/ET
receipts, a scientifically admitted snow-cover/thermal/radiation model, and
real hillslope/watershed/default qualification are not replaced by this API.

### Final bounded increment disposition

Ran: full-workspace nextest profile `full` on clean committed source
`03816e9c69aa8419ad9827e3a15d1e5e3e70109b`: **2585 PASS, zero failed,
38 existing profile skips**, 692.145s. Run ID
`01ea9b0d-f981-45ed-968a-23b90e01d8af`; raw output retained at
`artifacts/material-full-frozen-03816e9c6.log`. No source edits or test-binary
rebuilds occurred during this run. The server restarted near its end; the
original nextest process survived and was observed to complete with this PASS
summary. Its original tool-session exit code was not recovered, so no fabricated
exit-code claim is made. The checkout remained clean throughout.

The primary review's sole remaining condition was exact-terminal full-profile
PASS; QA's remaining conditions were durable terminal focused evidence and the
frozen-source full PASS. Parent verified those explicit conditions from
`material-native-terminal.log` (39/39), final format/Clippy exit0 and the full
summary above. All reviewer-owned code/test fixes had already been verified by
the same reviewers before restart. No new source fix or substitute review was
introduced after their approval. The prior failed full attempt remains FAIL;
the clean-source run supplies the current required evidence.

The v8 material-event authority can therefore be marked active for its exact
bounded API. This disposition/authority-status update changes no equations,
guards, default selection or Rust source. Full verification binds source03816e9c6;
subsequent changes are evidence and documentation only. Local source commit and
all retained evidence are in this checkout; nothing was pushed.

Additional scientific blocker resolution: adviser /root/cutover_science and
independent primary /root/cutover_correctness examined a deposition-mantle
correction. State S=B+f*c can preserve covered-only deposition and uniform
ablation between snowfall/refreeze events. However, resetting that mantle on
arbitrarily small new snowfall erases a finite plateau: with N20, f=.5, S10,
c4, B8 and subsequent loss1, the zero-snowfall result remains f=.5 while the
epsilon-snowfall limit is .4815721417654794. Keeping the old mantle on expanded
cover creates unowned mass; rescaling it silently redistributes old deposition.
Both reviewers conclude this is not a complete snowfall model. No disconnected
mantle prototype or production snow promotion was made.

Remaining scientific direction must define a complete snow population/distribution
model with old-footprint custody, allocation of new snowfall, mass/enthalpy/
geometry closure, ablation order and continuous small-snowfall behavior. A
source-backed complete model or an explicitly qualified new spatial closure is
needed; additional scalar history patches do not establish that authority.
Following admission, the outstanding execution work is authoritative forcing
ingestion, continuous hydrology/ET receipts, real lane/day transaction ownership,
snow thermal/radiation integration, hillslope/watershed qualification and default
activation. The existing full-model default is unchanged.

Disposition-only checks: direct A0 admission PASS (45 contracts, four science
surfaces; `artifacts/disposition-a0.log`), SC unit compliance PASS
(`artifacts/disposition-units.log`), and no Rust diff from tested source03816e9c6.
Raw command logs retain their original trailing blank lines; maintained source
and documentation pass whitespace checks.
