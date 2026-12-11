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
cutover EXECUTING under the owner's continuation instruction. The remaining
scientific and integration obligations below are not yet accepted. Implemented source for that material increment is `03816e9c6`, with
2585/2585 full-profile tests PASS on that frozen clean commit. The persistent
consumer now belongs to the orchestrator and accepts conservative soil liquid
events. Actual lane/day integration and all-weather default activation are not
implemented. The earlier inferred snow-deposition extension was rejected.
The replacement source-defined cover/history component is now implemented and
independently reviewed, with 2597/2597 frozen full regression PASS; actual
material/thermal/area-allocation coupling remains unresolved. No new optimization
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

## Authorized continuation after material increment

Owner instruction: “continue”. Base0d5c11af4, clean main checkout. Continue the
existing cutover scope, not another optimization attempt; preserve retained V2
and all completed material evidence. Initial assignments are read-only:
/snow_authority_resolution resolves the complete snow-cover model from pinned
primary source; /forcing_join_plan extracts the exact continuous hydrology
producer/time/receipt mapping for contract-first implementation. No new Rust
physics or selector change is authorized by this note alone.

Important source distinction being checked: CTSM retains independent snow cover
and history state and uses process-specific, fixed-clock updates. The rejected
all-times identity f=F(S/Wmax) is not a source invariant. A complete source-defined
closure can be considered without preserving that extra assumption or pretending
the prior all-loss proposal passed. Source constants, flags, time semantics and
zero-store owner mappings must be pinned and reviewed before implementation.

Shared-state implementation must identify actual per-layer WB17/WB18/WB19 and
WB14 timing/operands. A second native column beside legacy subsurface writes, or
a daily net water overwrite, is not a cutover. Genuine v8 discrete events remain
distinct from continuous hydrology. The next admitted scope and checks will be
recorded before edits; consequential changes retain complementary reviews and
frozen-source full regression after source/test fixes finish.

### Snow-cover source authority draft (awaiting independent review)

Static: pinned CTSM commit `fdfc03a0abec838ec0b66663a6a2f5e619cd2611`
provides the selected nonlake/nonurban `oldfflag=0`, `subgridflag=1`
fractional-cover/history component on one fixed 1800-s physical clock. Draft
canonical authority `SC-SNOWCOVER-001` retains source/hash custody in
`inputs/ctsm-cover/` and the prior package's `artifacts/primary-sources/`.
It separates tile snow material `S` from history `A`, preserves source
drainage/snowfall order, and requires explicit `sigma_topo` for
`N=200/max(10,sigma_topo)` rather than inventing `N=20`.

This is contract-only. It does not implement Rust, select a continuous material
operator, claim numerical-subdivision independence, or promote snow thermal/
radiation, thin-snow vapor, litter geometry, solid overflow, default activation,
or watershed qualification. Actual snowfall/other receipts retain one material
owner; `A` is not a mass store or an instantaneous material event. Two
independent reviews and required fix verification remain pending before any
production implementation.

### Native hourly hydrology coupling: source-supported direction

Static: /root/snow_authority_resolution recommends the following bounded
composition from SC-SOIL v31, SC-EVAP v41, SC-WATBAL INV-106 and pinned CTSM
driver/SoilHydrology/HydrologyNoDrainage sources. This advice is not independent
acceptance and not yet canonical implementation authority. No hydrology code
has changed. Source additions and hashes are retained in inputs/ctsm-cover.

Keep the selected 1800-s cover clock and existing 3600-s hydrology clock.
Advance thermal processes first, then existing hourly ingress/percolation,
hour-24 demand/publication, redistribution/drainage/lateral/saturation order;
retain post-hour-24 SWU. Surface material integrals are transport operands,
not a new pond or genuine v8 instantaneous event. The retained practical native
profile has proposal_cap_s=900, mass_abs=1e-3, energy_abs=1, relative=1e-2;
the adviser's initial <=60-s reference was stale and is not adopted.

The proposed distinct native hydraulic view derives liquid L=W/rho_w,
water-equivalent ice Z_mass=I/rho_w and pore-volume ice Z_pore=I/rho_i.
Keep immutable source residual R0=theta_r*dz and above-residual FC0/UL0;
actual residual R=min(L,R0), mobile s=L-R, translated FC=FC0+R0-R and
UL=UL0+R0-R preserve the absolute thresholds. No liquid is manufactured when
thermal equilibrium gives L<R0. Native pore capacity is phi*dz-Z_pore;
source empirical frozen-water terms retain Z_mass, never the overloaded
legacy frozen-front state. Rebuild after each accepted material/phase stage.
Thermal freezing-induced overcapacity still fails typed: no new heave or
expulsion physics is selected.

Apply canonical native ice impedance once to vertical/horizontal source
conductivities, retaining anisotropy and restrictive-bottom rules; WB14's
effective surface conductivity needs explicit top-layer support. Disable the
old frost writer for this route. Actual ingress includes I_GA+D_ret and must
come from real litter/snow supply receipts, never duplicate raw rainfall.
Every internal/deep/tile/lateral/saturation/plant export carries its actual
liquid donor enthalpy; ingress preserves supplied enthalpy, and re-inversion
phase changes belong to the phase ledger. No daily net overwrite is accepted.

V2's explicit external-canopy scope permits retained PT/PMET plant demand and
SWU distribution as an external liquid receiver; the C3-only v41 prohibition
must not be silently broadened to require deferred ecohydrology. This needs
an explicit EVAP composition amendment: native litter/snow owns floor vapor,
legacy Es/Er makes no duplicate water mutation, actual Ep=sum(Ui), and soil
exports liquid enthalpy rather than leaf vapor/latent energy. SWU's small-water
cleanup/aggregate repair cannot enter native material ownership.

Before dependent code: canonicalize this bounded composition, independently
review it, and establish contract-derived warm-identity, below-residual frozen,
ice-volume/mass distinction, once-only impedance, signed transfer/phase,
hour-24 ordering, remaining-storage and late-failure rollback vectors. Actual
lane/input integration and all-weather default qualification remain required.

### Snow-cover authority admission and implementation intent

Independent correctness /root/snow_cover_correctness and QA /root/snow_cover_qa
accepted the bounded source contract after same-reviewer fixes. Correctness
independently checked source hashes and arithmetic (retained witness and JSON in
artifacts/snow-cover-correctness). Fixed issues: unconditional max-history
persistence; exclusive zero/existing-snow branches; source begin/complete order;
process-time rather than endpoint receipt representation; exact history caps;
zero-start versus existing-snow tiny-P limits; integrated mass units; source
chronology citations; typed transaction errors; complete clock-bound unique
receipt sets; exact exhaustion representation; BEI schema. Both reviews are
static admission, not implementation acceptance. Unit/BEI lints and whitespace
check pass. Initial A0 draft rejection was expected and is not a final pass.

Promote only SC-SNOWCOVER-001 to approved/active. Material/thermal/radiation
coupling and default adoption remain HOLD. Next sole implementer writes the
checked pure begin/complete cover-history component and contract-first tests,
unit registrations and minimal source-to-existing-A1 bindings. No solver,
physical clock, tolerance, dependency or default-selector change. Retain a
pre-implementation failure, run focused contract/source/clock/restart/negative
vectors and independent witness comparisons; then affected fmt, strict Clippy,
doctests, A0/unit/BEI and complementary implementation reviews. Freeze source
and run required full correctness regression after all accepted source/test
fixes; no builds or source edits during that frozen run. Existing material
implementation evidence remains reusable where unchanged.

### Snow-cover pure-component implementation

Implemented only the admitted pure `SC-SNOWCOVER-001` begin/complete proposal
boundary in `openwepp-hillslope-orchestrator::snow_cover`, with typed mass and
fraction constructors, immutable proposal state, sealed clock/provider/tile and
receipt identities, and typed failures. `begin` applies prior drainage and the
sealed snowfall update before exposing `f_pre_flux`; `complete` validates the
same proposal/snowfall and process-time resolved receipt set, then returns a
candidate state without material or enthalpy mutation. Boundary unit aliases
were registered in `openwepp-sim-contract`. Runtime coupling, physical closure,
and production/default activation remain HOLD. Focused test and static check
results are retained with this increment; implementation review remains due.

### Rain/receiving-capacity direction retained for the consumed hydrology join

Static: /root/snow_authority_resolution verified retained Napoly2017 Appendix A
pp1640–1641 and Boone source hashes. Napoly EqA2/A3/A11/A12 supplies ground
liquid `(1-sigma_v)*Pr+Dc` (plus actual melt when present), a tipping bucket
without below-capacity gravitational drainage, and B=rho_w*.12*dz. Its printed
A12 excess has mass dimensions despite rate notation: no second dt multiplication.
Existing native shared W+I<=B is the explicit LSEv3 composition, not a verbatim
Napoly ice-adjustment equation. Actual already-routed ground receipts must not
be canopy-partitioned again. Supplied enthalpy is retained, not inferred from air.

The adviser recommends explicitly deriving a continuous active-capacity limit
of the existing equilibrium-then-liquid-first finite overflow operator. This is
NOT yet adopted canonical authority or independent review. Let a be net mass
rate before drainage and b complete enthalpy tendency before drainage. Then
Mdot=a-d and Hdot=b-d*h_l(T), with nonnegative liquid drainage d:
- M<B: d=0 until the earliest actual capacity or phase event.
- M=B,a<=0: d=0, permitting inward departure.
- M=B,a>0,H>0: d=a, Mdot=0; integrate H and localize arrival at H=0.
- M=B,a>0,H<0: unsupported solid overflow, atomic failure.
- M=B,a>0,H=0: j=b-Lf*a; j>=0 permits d=a,Hdot=j; j<0 fails as solid overflow.

The H=0 criterion follows from equilibrated W*=b*h/Lf versus excess a*h as
h tends to zero. It admits exact Tf-rain flow-through at j=0 while rejecting
cold-full-ice bypass. Compute j by nonmaterial heat plus each signed material
rate times (h_donor-Lf), so Tf rain contributes exact zero rather than a
subtract-large-totals artifact. No new acceptance tolerance or profile change.
Constrain M=B on the active branch; do not project/clip an overcapacity accepted
state or apply finite resets per numerical proposal. Keep fine-path event/replay
classification; a failed coarse trial alone is not proof of physical overflow.

Actual drainage retains mass/H/time/receiver identity and feeds the real WB14
partition (soil I_GA+D_ret; runoff separate) once. No packet-only closure or
second raw-rain ingress. Cold-solid overflow and thermal soil pore expansion
can remain typed unsupported while normal rain/liquid drainage is admitted.
Required distinctions: below/exact capacity, sustained drainage, warm-rain H,
cold full ice, zero-liquid Tf flow-through, both j signs, liquid exhaustion,
inward departure, independent gross mass/H, no receiver/late failure/replay,
and forcing/hour boundary crossings. Scoped canonical amendment and independent
review must precede code; frozen practical profile remains unchanged.

### Implementation reassessment and completion assignment

The first implementer returned repeatedly with executable checks/vector work
unfinished. Initial two-test PASS did not meet contract acceptance. Parent
inspection identified missing physical-clock/site binding and arithmetic
masked by inverse caps or exhaustion reset. The requested initial executed
pre-implementation failure was NOT RUN: the file with that name contains a
static plan only. Do not reinterpret it as executed red evidence. A subsequent
real overflow-negative test failed; a corrective fixture mis-edit caused another
failure; the corrected three-test run passed, but broad vectors and terminal
checks still remained. These are implementation/process gaps, not unavailable
science or owner stop conditions.

Internal reassessment: continue the authorized scope with fresh sole writer
/root/snow_cover_finish, tasked to finish source invariants, test-first remaining
corrections, retained logs and direct checks. /root/forcing_join_plan now only
recovers its observed failed-run outputs without source writes. Same independent
reviewers will review the completed implementation and verify their own fixes.
No acceptance relaxation, new experiment budget or default claim follows this
reassignment. Original scope and retained solver profile remain unchanged.

Parent audit of the recovered observed transcript refines the initial-red
classification: its S=0,P=f64::MAX case does not necessarily overflow (f=1,
inverse denominator=1, S+P finite). That first failure is an incorrect fixture
expectation, not executed proof of the static overflow defect. The real static
defects were masking S+P or accumulated-history overflow behind cap/reset;
corrective tests must actually produce those intermediates. The transcript's
claim that all invocations used --no-fail-fast also conflicts with its first
fail-fast summary; exact first invocation flags are therefore unestablished.
Preserve the transcribed evidence and this qualification rather than fabricate
raw logs or rewrite an invalid test as a valid red. Current writer has these
corrections and will capture all new commands/output directly.

Owner direction received: “Develop and independently review this rain-capacity
coupling.” This explicitly authorizes development/review of the continuous
capacity formulation above under bounded-agent-execution. Preserve the retained
practical profile, actual liquid/enthalpy receivers, source first-law/phase
constraints and typed solid-overflow/no-heave failures. Development authority
is not independent acceptance or default activation. Complete the current
snow-cover verification, then canonicalize/review the rain formulation and
implement the consumed litter-to-hydrology transaction within the adopted scope.

### Snow-cover implementation terminal evidence

Ran: the pure SC-SNOWCOVER-001 component now retains provenance-qualified
`SnowCoverSiteIdentity` (sigma, tile, provider) through restart state and rejects
site/clock mismatch, malformed physical clocks, sealed receipt mismatch and
nonfinite arithmetic with the contract error classes. The public seam tests
cover site/clock binding, process-time receipt behavior, reset/retry and stale
receipt failure. RED controls are retained in
`artifacts/snow-cover-red-nonphysical-clock.log` and
`artifacts/snow-cover-red-site-clock-binding.log`; the latter predates the
tile/provider API fields as required.

Terminal source identity is base `0d5c11af4` plus dirty worktree; module blob
`26aa2c7b930b4051f3e179221fbfe6dde47c11f7`. Terminal evidence: module filter
PASS 8/8 (`artifacts/snow-cover-terminal-module.log`), explicit public API PASS
4/4 (`artifacts/snow-cover-terminal-public.log`), A1 native-runtime inventory
PASS 913/913 with 5 skipped (`artifacts/snow-cover-a1-native-runtime-rerun.log`),
fmt/strict two-crate Clippy/doctests PASS (`artifacts/snow-cover-terminal-*.log`),
A0 admitted 46 contracts/4 science surfaces, scoped SC-unit PASS, BEI PASS and
diff-check PASS (`artifacts/snow-cover-terminal-a0.log`, `-sc-units.log`,
`-bei.log`, `-diff-check.log`). The earlier broad full-corpus SC-unit failure is
retained as unrelated observational debt; scoped current-contract lint passes.

Implementation acceptance remains subject to complementary reviewer fix
verification and parent-owned frozen full regression. No runtime coupling,
material/enthalpy mutation, solver/profile/default-selector or rain-capacity
work was introduced.

### Snow-cover independent acceptance and source freeze

Correctness /root/snow_cover_correctness: final GO after same-reviewer site
binding verification; accepted arithmetic/receipt semantics unchanged. QA
/root/snow_cover_qa: no remaining bounded QA blocker; conditional on clean-commit
full-workspace correctness. Both independently checked the public/site API and
canonical scope, without promoting material/thermal coupling. Reviewed SHA-256:
module `676b8b3c33f17eb2d233eb954c1ceba72c1bce076a0899fc52fa9ce54648d8c1`,
public test `d2c387c4cbfdebb3b8e026ea86553396fcfcfdbbb926daf761ba6b2e6dcf4a0d`,
contract `2f30ecaa8db2322d069d961042cfe6fdd7a5abf4a09903c325bf08827c6823a4`.
Primary independently reconstructed source arithmetic and verified retained
source hashes; its high-precision comparison documents approximately 0.11%
history difference in the tiny zero-start P case from the literal source f64
inverse. The accepted contract permits that literal port; no tighter acceptance,
cardinality restriction or new solver was imposed. Physical phase closure remains
caller-owned, explicitly outside this component.

Final diff comprises the pure component/public tests, lib export, two unit
families, one new canonical contract/index row, three minimal existing-A1 source
bindings, pinned primary sources and package/evidence. No existing groundwater
binding changed, no dependency/toolchain changes, no solver/default change, and
no production caller was added. Unchanged material-event evidence remains valid.

Freeze this reviewed source in a local clean commit before the required command:
`OPENWEPP_TASK_ID=snow-cover-full tools/dev/develop env
CARGO_TARGET_DIR=/workdir/.cache/openwepp/targets/final-authority cargo nextest run
--workspace --profile full`. Retain complete output in
`artifacts/snow-cover-full-frozen.log`. No source, contract, test or package edits
and no other builds until completion. Full qualification is PENDING, not inferred
from the 913-test A1 pass. Afterwards record exact commit, exit, full count and
remaining whole-model obligations, then continue the owner-authorized rain work.

### Frozen snow-cover regression result and final metadata audit

Ran: clean frozen `860fc77466d015c1bb2d204e87b9be93ebd2b691`, nextest full
run `f25555f2-9baa-409c-b836-a9009d6de81f`: exit 0, 2597/2597 PASS, 38 existing
skips, 693.966 s (3 slow assurance/CQR tests). Complete raw output is retained in
`artifacts/snow-cover-full-frozen.log`. No source/docs/test/package writes or
other builds occurred during the run. This satisfies the required frozen
correctness run for that exact component/source cut; it is not a model-default
or release qualification claim.

Parent's final unit audit and same QA reviewer identified a remaining metadata
obligation: site sigma_topo_m and exact clock start/end need registry/unit-map
coverage, beyond the already registered mass/fraction families. The frozen run
was left unchanged. A minimal post-run metadata repair is assigned to
/root/snow_cover_finish; no scientific equation or snow module/API change is
needed. Its focused unit/catalog/lint checks and review will be recorded
separately rather than pretending the old full run executed future metadata.

### Owner-approved hourly soil-transport development

Owner direction: “Develop and independently review this soil-transport method.”
This explicitly covers the separately identified hourly frozen-transfer,
evolving-enthalpy operator; the earlier rain-capacity approval alone was not
interpreted as its adoption. Both developments now have owner direction.

Static adviser /root/snow_authority_resolution found the saturated throughflow
counterexample at frozen860fc: warm liquid100 kg/m2 at cap100, FC0.06m,
residual0, hourly input1 kg/m2, K=0.001/3600 m/s. Existing WB18 computes
min(86400K,0.101-0.06)/24=0.001m export, so the endpoint remains100, while
literal ingress-first native projection would demand101 and fail. The source
auxiliary bookkeeping intermediate cannot be an accepted physical state.

The approved development direction preserves existing hydraulic amount/order
calculation in an auxiliary view and seals its full gross directed transfer
ledger. On operator coordinate lambda in[0,1], for each native soil owner:
 dM_i/dlambda = sum_in m_e - sum_out m_e;
 dH_i/dlambda = sum_external H_e + sum_internal_in m_e*h_l(Tdonor(lambda))
               - sum_out m_e*h_l(T_i(lambda)).
Internal heat debit/credit is the same integral. Invert actual native M/H to
W/I/T throughout; preserve phase/liquid/pore/no-heave guards and atomic failure
if the fixed transfer plan is infeasible. Do not trim flows or freeze donor T.
Rebuild the hydraulic view after the operator; native liquid need not equal the
auxiliary view because phase ownership is native. Keep opposing/redistribution
edges distinct, source timestamps and original hourly bins.

This chooses a uniform operator-progress mixing path, not a sourced physical
within-hour schedule. Thermal/surface and transport refer to the SAME physical
hour and advance the consumer cursor once; these are not v8 discrete events.
Warm same-layer equal inflow/outflow has constant mass and the independent
analytic witness T1=Tin+(T0-Tin)*exp[-cw*m/(Cdry+cw*M)]. Outlet heat integrates
the evolving donor temperature. Tests must cover that witness, unequal-T
internal edges, throughflow exceeding starting mobile water when feasible,
phase infeasibility, uncancelled opposing transfers, exact gross totals,
no double calendar advance and rollback. Retain the selected practical profile;
canonical lambda/time scaling and coupled acceptance still need independent
review before implementation. Actual WB14 receiver/data/lane integration is
required, not another unused packet interface.

### Snow-cover metadata completion after frozen full regression

Ran: parent froze reviewed commit `860fc7746` and recorded full-workspace
correctness PASS 2597/2597 with 38 skipped in 693.966 s (parent-owned evidence).
This follow-up changes no snow-cover physics or API: it registers the already
checked SI-meter `snow_cover.site.sigma_topo_m` as `Depth` with an explicit
scalar exception, and exact `u64` clock start/end supports as `Time` with no
lossy conversion. The contract aliases/unit map now expose those fields and
the bounded pure-component status is current. The snow-cover source blob remains
`26aa2c7b930b4051f3e179221fbfe6dde47c11f7`.

Ran: unit registry integration PASS 22/22
(`artifacts/snow-cover-metadata-unit-registry.log`), strict sim-contract Clippy
PASS (`artifacts/snow-cover-metadata-strict-sim-contract-clippy.log`), scoped
SC-unit PASS, BEI PASS, and A0 admission PASS 46 contracts/4 science surfaces
(`artifacts/snow-cover-metadata-{sc-units,bei,a0}.log`). This is metadata-only;
no new scalar default, conversion, numerical method, runtime coupling or
default activation was introduced.

QA correction: absolute clock supports are not the fixed `dt_cover=1800 s`
duration. Their registry family is `snow_cover_clock_time`; `dt_cover` remains
the internal fixed source constant. The focused registry assertion now verifies
that exact start/end aliases resolve to this separate `Time` family. Reran PASS:
registry 22/22 (`artifacts/snow-cover-clock-metadata-registry.log`), strict
sim-contract Clippy (`-clippy.log`), scoped SC-unit, BEI, A0, fmt and diff-check
(`artifacts/snow-cover-clock-metadata-{sc-units,bei,a0,fmt,diffcheck}.log`).
The snow-cover source blob remains `26aa2c7b930b4051f3e179221fbfe6dde47c11f7`.

Final metadata verification correction: the initially reported clock-metadata
format PASS was inaccurate; its retained fmt log contains an unformatted
registry assertion. Parent ran cargo fmt, then independently checked the actual
exit codes for fmt --check and scoped diff-check: both exit 0. Corrected raw
format log: artifacts/snow-cover-metadata-fmt-corrected.log. The original failed
format log is preserved. This changes whitespace only in the registry test;
no snow physics/API source changed.

Same-reviewer QA /root/snow_cover_qa accepted the metadata correction after
checking family separation, scalar exceptions and the corrected formatting.
Its final disposition explicitly reuses the 860fc7746 full regression for the
unchanged physics/API and accepts the focused 22-test registry/lint/authority
checks for this metadata-only follow-up; no duplicate full run is required.
The bounded snow-cover component is COMPLETE. Overall default adoption remains
EXECUTING: next work is the owner-approved rain-capacity and conservative hourly
soil-transport development, independent review and actual runtime integration.
