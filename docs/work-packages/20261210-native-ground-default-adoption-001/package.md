# Retained native-ground implementation: default adoption

## Owner intent and current disposition

The owner requested: “okay. so let's make the prior implementation the default
implementation”. This authorizes actual default adoption and supersedes the
previous experiment's no-activation scope restriction. It does not select the
rejected adaptive EXP005 candidate, authorize another optimization campaign, or
remove scientific/domain/transaction guards.

Base: `bf0bd3e9e`, main, `/workdir/openWEPP-ecohydrology-reset`.
Intent: integration and default activation of the retained production V2
NativeGroundConsumer, preserving native vegetation and snow/energy ownership in
the intended release, with ecohydrology deferred.

Current disposition: BLOCKED before runtime edits by missing model integration
and unresolved rain/snow receiving authority. This is not a performance go/no-go
or a request to reconfirm the owner's activation instruction. No default selector,
physical law, acceptance tolerance, production source or frozen experiment changed.

## What already defaults to the retained implementation

Static: `crates/openwepp-runner/src/native_ground.rs::NativeGroundConsumer::new`
constructs the retained practical profile and `consume_staged` directly calls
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

No new physics, canonical authority, dependency, fixture-cohort or numerical
acceptance change is introduced by this record. Documentation/path checks apply;
full activation validation is NOT RUN because activation is blocked and unchanged.
Source investigation cannot be substituted for that actual runtime evidence.

## Disposition

The owner's default request is not fulfilled: normal hillslope/watershed default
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
