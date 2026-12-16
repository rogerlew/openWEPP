Static + inspected supplied evidence — bounded kernel-join review
Reviewer: `/root/a_science_review`
UTC: `2026-12-16T01:30:10Z`–`2026-12-16T01:34:37Z`
Base: `e4418297529203a1ac7443085ef63ce5b4c5830f`
All five reviewed hashes matched `native-a-kernel-freeze.sha256`.

## Findings

1. **High — the ordinary join does not enforce the required plant-free declaration before proposal.**

   Locations:

   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1572-1596`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/01_publication.rs:154-169`
   - `crates/openwepp-runner/src/hillslope/supplied_native.rs:282-307,323-357,906-952`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs:797-809,2809-2812,3029-3040`

   Evidence: `run_supplied_native_daily_packet` accepts the generic native root-demand packet and immediately enters native hydrology. The packet validator requires only matching identity, nonempty lineage and nonnegative LAI. Runner conversion does not carry an unforgeable validated `PlantFreeDay`; it merely compares five declaration values with the root-demand DTO and does not require them to be zero. The daily inventory explicitly permits Plant egress, accepts any final `Ws∈[0,1]`, and commits that stress.

   Thus a nonzero root/LAI/demand can enter this supposedly ordinary plant-free lane and commit Plant export and `Ws != 1`, contrary to `INV-PLANT-045`, whose enforcement path explicitly includes the native join and requires failure before proposal.

   Required fix: carry a sealed, binding/day/support-matched plant-free witness or equivalent unforgeable qualification into this entry point. Before any proposal, enforce the complete exact-zero state/operations/tissues/demand declaration and prior `Ws=1`; before commit, require zero plant export and sealed final `Ws=1`. Add nonzero root/LAI/Ep/withdrawal and `Ws!=1` rollback tests.

2. **High — supplied area identity is lost, and the result exposes the wrong lane-ID namespace.**

   Locations:

   - `crates/openwepp-runner/src/hillslope/supplied_native.rs:471-503`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/00_core_frames.rs:296-303,359-380,1730-1758,2664-2676`
   - `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1596`

   Evidence: `initial_frame` leaves `DirectLaneConstructorInputs::from_topology`’s hard-coded `area_m2=1.0` instead of projecting `run_binding.area_m2`. `DirectNativeGroundBinding` carries no area, so the join cannot perform the contract-required exact area check before proposal. Separately, `DirectSuppliedNativeDailyResult::lane_id` is populated from the Direct internal one-based OFE ID; for this single lane it is `1`, while the supplied/native-sink identity is contractually lane zero.

   Required fix: retain and compare supplied `area_m2` in the qualified native binding/result and initialize the Direct lane from it. Return contract lane ID `0`, or rename the one-based value as an internal OFE identifier and add a distinct zero-based supplied lane ID. Test a non-unit area and assert exact result identity `{run_id, lane_id:0, day}`.

3. **Medium — ordinary cursor failures use the wrong error taxonomy and reconstruct authoritative time through unchecked `f64` arithmetic.**

   Location: `crates/openwepp-hillslope-orchestrator/src/direct_runtime/03_executor.rs:1573-1589`.

   Evidence: topology, missing packet/owner, overflow, partial cursor and day mismatch all return `UnsupportedNativeGroundJoin`. Revision 15 requires stable `DirectDomainViolation { field: "supplied_native_v1.*" }` join errors, except native caloric/inversion errors. The cursor also computes `86_400.0 * completed as f64`; authority requires checked integer `86400*d` arithmetic and checked conversion, so large exact interval identities must not become accepted through rounded floating-point equality.

   Required fix: use the stable supplied-native error fields and checked integer day/start/end arithmetic with lossless conversion into the existing time carrier.

4. **Medium — current focused tests do not exercise the join’s meaningful rollback and receiver obligations.**

   Location: `crates/openwepp-runner/src/hillslope/supplied_native.rs:1038-1063`.

   The replay test fails before hourly execution. Required bounded additions:

   - A failure reached after earlier hourly proposals, ideally hour 23, must leave the complete frame bitwise/equality unchanged.
   - Exact committed cursors must be 24/86400 and 48/172800.
   - Assert result run/day/lane-zero identity and non-unit-area custody.
   - Reject nonzero plant-free declarations before proposal.
   - Demonstrate the changed day-two forcing in a retained receiver receipt/result, not only in the projected input.
   - Exercise `accepted_piece_counts()` and require 24 positive committed counts.

## Accepted portions

Static inspection supports the underlying transaction mechanics:

- Native hydrology runs on a cloned day candidate.
- Full-frame restoration wraps all post-precondition failures.
- `DirectNativeDailyInventory::from_receipts` independently reconstructs closure, and lane commit reconstructs and validates it again before replacing native owner or sealed stress.
- Native commit returns before legacy reconciliation/publication/ET/erosion writers, so I found no duplicate committed water writer in this bounded path.
- The returned inventory is constructed before commit but already fully reconstructed; commit validates an equivalent clone before the result can be returned.

Inspected `native-a-packet-execution-nextest.log`: 5 focused tests passed, 331 skipped. I did not rerun Cargo because the root-owned full-workspace session was active.

Residual scope: the unfinished strict decoder, CLI, public sink, assurance refresh and full-workspace disposition were not reviewed or accepted here.

**Bounded verdict: HOLD on the kernel join until findings 1–3 and their focused tests are corrected.**
