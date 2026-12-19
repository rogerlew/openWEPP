# Correctness review: revision-45 warm-wet production support

Reviewer: `/root/correctness` (same independent reviewer as the approved warm-wet authority clarification). Scope is the frozen warm-support implementation in `crates/openwepp-hillslope-orchestrator/src/native_ground.rs`, not V4 publication, optical qualification, or overall production acceptance.

Static: reviewed `native_ground.rs` SHA-256 `9d27bce54377617f4a4af24839523415ad0aad2d26ba7bca5863f5c33235122b` against SC-NATIVEGROUND-001 revision 45 and the accepted crossing clarification. Inspected the elementary operator, event-resolved pieces, full/two-half probe and localizer, outer proposal loop, closure/commit path, and tests at lines 6819-6977.

Ran: no new Rust workflow was run because the parent-owned frozen candidate build/run was active. Inspected `artifacts/validation/warm-wet-focused-r3.log` SHA-256 `3be28bbaf879d0d6f928d8900d778d902d94beec60249422e3eb820fcd226086`, which records five selected tests passing and 923 skipped. This is supplied execution evidence, not a workflow run by this reviewer.

## Findings

### High — selected warm starts outside the certified temperature/soil envelope fall through to the old controller

`native_ground.rs:4045-4094` uses `Option<f64>` both for “revision-45 warm support is not applicable” and for “the warm/free/all-liquid start was selected but its litter/soil envelope is unsupported.” In particular, lines 4066-4074 return `Ok(None)` for a selected warm start whose litter is outside `[Tf,320 K]`, whose soil endpoint is outside that interval, or whose soil contains ice. `warm_wet_candidate_certificate` then treats every `None` as unconditional success at lines 4104-4107, and the outer loop omits the warm ceiling at lines 6049-6054.

This violates revision 45: a selected warm start or candidate that fails the temperature/soil certificate is a `NumericalSupportLimited` feasibility rejection handled by the existing shared halve/replay/minimum-progress response; it must not fall through to the weaker conduction-only support. Active vapor remains the distinct immutable-start hard `Unsupported` error. A genuinely nonapplicable state (for example, another caloric/capacity regime) must remain distinguishable from selected-but-unsupported warm support.

Required correction: represent at least those three outcomes without mapping selected certificate failure to `None`, propagate selected envelope failure through the existing numerical-support response, and add litter-above-320, soil-above-320, and cold/icy-soil tests proving no old-controller admission. Do not add a second solver or replace the authority's shared support retry with a new hard error.

### High — `Some(canonical zero rain receipt)` bypasses per-piece warm checks in the production full/two-half path

Revision 45 admits both no rain receipt and the canonical exact-zero receipt as the same no-ingress regime. The production path is not equivalent:

- `event_resolved_piece` calls the checked `elementary` operator only when `rain.is_none()` (`native_ground.rs:4581-4610`).
- With `Some(zero)`, `stage_rates` yields zero ingress and, ordinarily, `a==0`; lines 4710-4713 then call `integrate_selected_event_piece`.
- `integrate_selected_event_piece_capacity` at lines 4518-4541 checks only the pre-existing conductive `cfl_limit` and invokes `elementary_with_rates_capacity` directly. It does not call `warm_wet_step_limit` or `warm_wet_candidate_certificate`.

The outer-start preclamp at lines 6043-6054 does not repair this: the first and second fine halves and localization replays have new immutable starts/rates. On the zero-receipt route they can therefore bypass fresh atmospheric/conductive support, hard active-vapor precedence at the new start, and the endpoint humidity/temperature certificate. This is exactly where revision 45 requires rechecking every elementary coarse/fine/replay piece.

The test `warm_wet_support_treats_none_and_canonical_zero_rain_equivalently` at lines 6955-6977 compares direct `warm_wet_step_limit` and `elementary` calls; it never exercises `advance_native_ground`, `fine_probe`, or the event-resolved `Some(zero)` branch, so its passing result does not cover the defect.

Required correction: route the exact-zero receipt through the same single canonical checked warm piece operation at every coarse/fine/localizer start, without duplicating constitutive math. Add a production-controller equivalence test for `None` versus `Some(zero)` and a test whose first half changes the second-half vapor/certificate or warm ceiling, proving the fresh second-half check and atomic rollback.

## Verified bounded behavior and residual tests

- For the `rain == None` route, ordering is correct: actual `stage_rates`, active-vapor error, warm ceiling, Euler candidate, then endpoint certificate (`native_ground.rs:4021-4039`). The outer proposal also preclamps before constructing a coarse/fine candidate.
- The case-2 certificate at lines 4108-4138 preserves unchanged total mass, recognizes only `g_start>0 && g_end<=0`, uses `[Tf,T_start]`, checks both soil endpoints, and applies the correct monotone humidity bounds. Fine-half event discovery precedes LTE and commits only the localized fine endpoint; no H projection or phase clipping was added.
- Exact `g==0` selection uses actual positive `hdot`; cooling and quiescent starts do not select warm support.
- The transaction structure retains rollback: state is cloned at entry and assigned only after all accepted pieces complete (`native_ground.rs:6017-6018,6347-6357`). The existing active-vapor rollback test verifies this only for `rain == None`; it does not cover the bypass above.
- The five focused tests are meaningful for deadband endpoints, a phase crossing/localizer, exact-boundary direction, a bounded near-equilibrium `None`-receipt advance with hard active-vapor rollback, and direct zero-receipt elementary equality. Missing evidence includes selected-start envelope rejection, production `Some(zero)` controller equivalence/fresh-half checks, a coarse-scratch crossing assertion, and regression execution beyond those five selected tests. Existing native-ground regression coverage should be rerun after the fixes, including pre-existing active-vapor/domain/capacity/event tests.

## Verdict

**HOLD for warm-support activation.** The `rain == None` bounded method is substantially aligned, but the two high findings allow unauthorized old-support admission. Same-reviewer verification of both fixes and the added focused regressions is required before broader native-ground regression and production qualification.

## Same-reviewer fix verification

Static source reviewed: `native_ground.rs` SHA-256 `89edafd8a348afa6d5eaf7617296ae50e0aedf6da548d058232102e23ee48920`.

Both high findings are fixed in this cut:

- `WarmWetSupport::{NotApplicable,Limited,Rejected}` now separates physical nonapplicability from a selected start that fails the certified litter/soil envelope. `elementary` maps `Rejected` to the existing `NumericalSupportLimited` route, and the candidate certificate maps it to failure rather than legacy admission. The outer preclamp uses only a certified `Limited` ceiling; the fine path owns rejection/halve/replay for `Rejected`, as required.
- `event_resolved_piece` now sends both `None` and an exact-zero rain receipt through the single checked `elementary` operator. Thus every coarse, fine-half and localization replay obtains fresh stage rates, active-vapor precedence, warm support and the endpoint certificate. No duplicate warm constitutive implementation was added.

The expanded focused evidence `artifacts/validation/warm-wet-review-fix-r5.log` SHA-256 `78bfd528e9219411aaba2cd91a29b886c4a92cdefb2007fb39608f6078996165` reports six selected tests passing. The zero-receipt test now exercises a complete 3600-second controller path and exact state/receipt equality against `None`, plus active-vapor rollback. The new envelope test exercises the represented 320 K endpoint/candidate escape, cold/icy soil rejection and full-call rollback. These tests close the two reported gaps.

The subsequent affected-crate run is nevertheless **FAIL**, not waived: `artifacts/validation/native-ground-review-fix-r1.log` reports 31 pass, two fail and 892 not run under fail-fast. Both failures are `Unsupported("warm wet active vapor")` in Direct tests whose objectives are cursor/sealed-Ws custody and hydraulic export. Their shared generic forcing keeps `specific_humidity_kg_kg=0.001`; after rain creates warm free wet litter, that fixture enters the active-vapor regime revision 45 deliberately rejects. This is correct production guard activation, not authority for weakening it.

It is legitimate to revise those two unit fixtures because neither test claims vapor-process coverage, provided the revised forcing/state prospectively establishes the certified zero-vapor support (or remains entirely in another already-supported physical regime), retains the original nonzero hydraulic transport/export and custody assertions, and explicitly asserts the intended fixture regime. Do not merely suppress the error, alter the guard, or choose humidity after observing an endpoint. Rerun both focused tests and the complete affected crate without fail-fast.

Updated verdict: **the two warm implementation blockers are resolved; bounded warm method is implementation-ready. Overall activation remains HOLD solely on the current affected-crate FAIL, fixture correction/rerun, actual two-arm/production comparison, and the package's other qualification obligations.**

## Full-run scientific-fixture adjudication

Inspected supplied `artifacts/validation/full-correctness-diagnostic-r1/full.log`. The full run remains FAIL. This narrow adjudication covers two additional tests whose asserted science cannot be replaced by generic zero-vapor success fixtures.

### `prescribed_two_layer_day_retains_condensation_vapor_out_and_signed_longwave`

The original test at `direct_runtime/03_executor.rs:5572-5702` expressly claims retained warm condensation, later vapor out, both longwave signs, 24 hourly receipts and daily closure. Its original forcing now reaches a free, warm, all-liquid litter start with active vapor, which revision 45 deliberately classifies `Unsupported("warm wet active vapor")`. Changing later humidity to the zero-vapor envelope would delete the vapor-out behavior the test names and asserts; treating that as the same passing regression would be test evasion.

Coverage-preserving disposition:

- retain the exact original forcing as a negative authority-frontier transaction and assert the typed active-vapor error plus complete day/cursor/inventory/owner rollback;
- if the canonical hourly path accepts a prefix before that error, preserve its actual retained condensation/longwave receipts and closure assertions through that prefix rather than reconstructing them with duplicate equations;
- create a separately named 24-hour success fixture for daily receipt reconstruction, commit and signed longwave under a **prospectively** certified zero-vapor envelope. Its forcing and expected evidence must be frozen before results;
- retain a positive vapor-out assertion only in an already-authorized physical regime reached by actual canonical execution. If the original later vapor out occurs only after the unsupported warm-free transition, that success claim is deferred until active-vapor warm support has separate authority and qualification; it cannot be zeroed, removed silently, or relabeled as covered.

### `rme_june::snow_melt_june_event_and_rollback`

The exact June benchmark at `openwepp-runner/src/hillslope/tests03/rme.rs:733-950` binds independent melt-prefix event times, condensation, ten soil-layer vectors and prefix energy, then assumes a successful bare remainder and whole transaction. `NativeGroundConsumer::consume_snow_melt` computes and closes the prefix first, then atomically invokes the ordinary bare remainder (`native_ground/melt.rs:157-203`). The exact June humidity makes that warm-free remainder actively vaporous, so SC45 requires failure and rollback. Changing humidity would also violate the June forcing identity checks and invalidate the frozen prefix benchmark.

Coverage-preserving disposition:

- retain the canonical melt-prefix calculation and its existing independent event-time, condensation, soil-vector and prefix-energy assertions inside the owning orchestrator module, using the actual `integrate_melt`/prefix close operation or a narrowly exposed test-only canonical prefix helper. Do not copy its equations into the runner test;
- make the public exact-June `consume_snow_melt` assertion expect `Unsupported("warm wet active vapor")`, with the consumer, cover and move-only request all exactly unchanged. This preserves the atomic rollback obligation at the real handoff;
- the old successful bare-remainder closure under exact June humidity is not authorized by revision 45 and must remain explicitly unqualified. A separate generic zero-vapor continuation from the accepted prefix may test handoff mechanics only if it has a distinct identity and prospectively derived evidence; it is not June scientific equivalence and cannot reuse the old numbered bare expectations.

These are legitimate fixture changes because they preserve the scientific prefix and turn the newly authoritative unsupported boundary into explicit coverage. Weakening the production guard, modifying frozen physical expectations until the test passes, or silently deleting condensation/vapor assertions is not legitimate.
