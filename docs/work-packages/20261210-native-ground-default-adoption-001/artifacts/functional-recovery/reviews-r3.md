# Milestone A authority correction 3: original responses

## /root/a_qa_review

Static correction-3 review — 2026-12-16T00:32:05Z to 2026-12-16T00:32:21Z. No Cargo/runtime commands run; `git diff --check` passes.

**Remaining blocker — P1, [SC-NATIVEGROUND-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEGROUND-001.md:1749).** `HourlyDiagnostic` requires `request_id:u64`, but the normative `Request` grammar defines only `interval_id` ([SC-NATIVEPARAM-001.md](/workdir/openWEPP-ecohydrology-reset/docs/specifications/science-contracts/contracts/SC-NATIVEPARAM-001.md:292)). No definition or equality binds `request_id` to `interval_id`/day/hour support. Thus the claimed exhaustive sink grammar permits a diagnostic ledger attached to an arbitrary request identity, weakening its receipt/clock audit linkage.

Required narrow correction: either rename `request_id` to `interval_id` and require exact equality to `Request.interval_id`, or add `request_id` to the Request schema with a unique deterministic formula and require equality in every hourly diagnostic/receipt/edge vector.

Everything else in the assigned correction scope is materially resolved: warm-start zero-ice admission, midnight UTC law, checked day/hour interval mapping, nested grammars, non-additive vapor-energy treatment, and explicit sink scales/ledger are now stated. This is static draft QA only, not runtime/default acceptance.

## /root/a_science_review

Static correction-3 review — **HOLD**

Review window: `2026-12-16T00:31:59Z`–`2026-12-16T00:34:27Z`
Base: `32686c3b737b983f0918560e0b054e1ecb6ef936`
Frozen scoped diff SHA-256: `dc6221c83dbf354f5d55b7af1c59677dd157e1ef847c7427f98fbc97d9c43a63`
No edits or Cargo/runtime execution performed.

## Findings

1. **HIGH — Several admitted DTO domains still conflict with the existing Direct validators.**
   Locations: `SC-NATIVEPARAM-001.md:271-293`; `direct_runtime/subsurface.rs:1479-1585`; `native_ground.rs:3102-3111`.

   Concrete mismatches:

   - Layer conductivity and lateral conductivity permit zero, while Direct requires each to exceed `WB11_ZERO_THRESHOLD`.
   - `field_capacity_theta_1` permits zero and `coca_1` permits zero or values above one; Direct applies its positive-fraction validation.
   - `upper_limit_m` permits zero, while Direct requires it above the positive threshold.
   - `solwpv_mode` permits negative `i32`; Direct rejects negative modes.
   - `drain_depth_m` permits zero; Direct requires a positive value above its threshold.
   - With 24 substeps and an enabled restrictive layer, zero restrictive-layer thickness is admitted by the grammar but rejected by Direct.
   - Boundary grammar does not require `reference_height_m > displacement_m`, although native conductance rejects the contrary.
   - The serialized `Request` omits the existing `NativeGroundRunRequest.trace` projection. The adapter therefore still needs an unstated value.

   Required fix: make these domains equal to the existing validators, including their threshold/conditional rules, and state that ordinary V1 deterministically projects `trace=false` rather than exposing tracing or inventing a default.

2. **HIGH — The claimed exhaustive sink grammar still loses required topology and retained receipt/state information.**
   Locations: `SC-NATIVEGROUND-001.md:1671-1680,1722-1779`; `direct_runtime/subsurface.rs:1611-1642`; `native_ground.rs:2562-2588,2791-2839`; `native_ground/hourly_transport.rs:14-34`.

   Evidence:

   - `Edge` has only `kind`, layer indices, and amounts. It omits the existing internal `source` and external `sink` enums plus transfer lineage. Consequently Plant cannot be distinguished from bottom percolation, tile drainage, lateral flow, or top saturation, despite lines 1775–1777 requiring an identified Plant subset and non-additive custody.
   - `Contact={layer,kind,value}` does not correspond to `NativeGroundCapacityContact`. The existing contact has no layer/kind field and instead retains time, bracket bounds, residual, certificate, capacity, initial mass, rate, and support with distinct units. The proposed object both invents fields and discards the actual certificate.
   - The prose requires accepted-step custody, but `HourlyDiagnostic` carries neither thermal `accepted_steps` nor transport `accepted_lambda_steps`.
   - The prose names `snow_contact_out`, but it is absent from `HourlyDiagnostic`/`HourlyLedger`.
   - `ColumnState` calls itself native initial/final state but omits litter `capacity_state`, which is persistent native state.

   Required fix:

   - Make `Edge` a discriminated union matching the existing ingress/internal/egress variants, including internal-source or external-sink identity and retained donor/receiver lineage. This is required even in the plant-free lane to prove no Plant edge occurred.
   - Either serialize the exact existing capacity-contact fields with their units, or remove contacts/accepted-step telemetry from both the public sink claim and grammar if it is intentionally outside the bounded publication. Do not retain the invented lossy `layer/kind/value` form.
   - Likewise, either retain `snow_contact_out` explicitly—fixed zero in this V1 snow-free domain—or explicitly exclude it from the public sink while preserving the in-process closure receipt.
   - Include litter capacity state, or rename `ColumnState` to an explicitly non-restart balance snapshot and stop claiming it is the complete native state.

## Prior findings now closed

- Warm-start initial inversion explicitly rejects any litter or soil ice.
- `theta_m`, residual storage, and zero frozen stores now have an exact projection.
- Upper-limit arithmetic order matches the source’s bit-sensitive calculation.
- UTC midnight, day support, day IDs, and `24*d+h+1` hourly IDs are deterministic.
- Day/SinkId identity contradictions are resolved.
- Vapor energy is correctly classified as a derived non-additive diagnostic.
- Daily residual equations and scale membership match `reconstruct_daily_closure`; WB14 partitions and diagnostic duplicates are excluded from the main scales.
- Plant-free zero state/demand and sealed `Ws=1`, transaction ownership, BEI/gate posture, and calibration limits remain accepted.

## Residual risk

No runtime evidence exists yet, as expected for this unadopted contract draft. After the two fixes, implementation still requires contract-derived positive/negative tests, independent sink reconstruction, topology/Plant-subset proof, and rollback verification.

**Verdict: HOLD pending the two exact corrections above.**
